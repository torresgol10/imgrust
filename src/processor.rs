use crate::cache::DownloadCache;
use crate::crop::{resize_crop, Gravity};
use crate::error::AppError;
use crate::params::{ImageFormat, ProcessParams};
use crate::watermark::{apply_watermark, WatermarkConfig};
use bytes::Bytes;
use image::imageops::FilterType;
// use image::ImageOutputFormat; // Removed in 0.25
use std::io::Cursor;
use std::time::Instant;
use tracing::info;
use image::DynamicImage;

pub async fn process_image(
    params: ProcessParams,
    cache: &DownloadCache,
) -> Result<(Vec<u8>, String), AppError> {
    let total_start = Instant::now();
    let url = params.url.clone();
    
    // 1. Download main image (with cache)
    let download_start = Instant::now();
    let bytes: Bytes = cache.get_or_fetch(&url).await?;
    info!("Download time: {:.2?}", download_start.elapsed());

    // 2. Download watermark if specified (with cache)
    let watermark_bytes = if let Some(wm_url) = &params.wm_url {
        let wm_start = Instant::now();
        let wm_bytes = cache.get_or_fetch(wm_url).await?;
        info!("Watermark download time: {:.2?}", wm_start.elapsed());
        Some(wm_bytes)
    } else {
        None
    };

    let format_param = params.format.unwrap_or(ImageFormat::WebP);
    let quality = params.q.unwrap_or(80);
    let target_w = params.w;
    let target_h = params.h;
    let blur_sigma = params.blur;
    let crop_enabled = params.crop.unwrap_or(false);
    let gravity_str = params.gravity.clone();
    let wm_opacity = params.wm_opacity;
    let wm_gravity_str = params.wm_gravity.clone();
    let wm_scale = params.wm_scale;
    let wm_padding = params.wm_padding;

    // Offload CPU-intensive tasks to a blocking thread
    let result = tokio::task::spawn_blocking(move || {

        // 3. Decode main image
        let decode_start = Instant::now();
        
        // Check for SVG (simple heuristic)
        let is_svg = bytes.starts_with(b"<?xml") || bytes.starts_with(b"<svg");

        let img = if is_svg {
            use usvg::{Tree, Options};
            use tiny_skia::{Pixmap, Transform};

            // Parse SVG
            let opt = Options::default();
            let fontdb = usvg::fontdb::Database::new();
            let tree = Tree::from_data(&bytes, &opt, &fontdb).map_err(|e| {
                AppError::ImageError(image::ImageError::IoError(
                    std::io::Error::new(std::io::ErrorKind::Other, format!("SVG parse error: {}", e))
                ))
            })?;

            // Determine dimensions (use requested size or default to SVG size)
            let svg_size = tree.size();
            let (width, height) = match (target_w, target_h) {
                 (Some(w), Some(h)) => (w, h),
                 (Some(w), None) => {
                     let h = (w as f32 / svg_size.width() * svg_size.height()) as u32;
                     (w, h)
                 },
                 (None, Some(h)) => {
                     let w = (h as f32 / svg_size.height() * svg_size.width()) as u32;
                     (w, h)
                 },
                 (None, None) => (svg_size.width() as u32, svg_size.height() as u32),
            };

            let mut pixmap = Pixmap::new(width.max(1), height.max(1))
                .ok_or_else(|| AppError::ValidationError("Invalid SVG dimensions".into()))?;

            // Calculate transform to fit the target size
            let transform = Transform::from_scale(
                width as f32 / svg_size.width(),
                height as f32 / svg_size.height(),
            );
            
            resvg::render(&tree, transform, &mut pixmap.as_mut());

            // Convert to DynamicImage (Rgba8)
            DynamicImage::ImageRgba8(image::RgbaImage::from_raw(
                pixmap.width(),
                pixmap.height(),
                pixmap.take(),
            ).unwrap())
        } else {
            image::load_from_memory(&bytes)?
        };
        
        info!("Decode time: {:.2?} (SVG: {})", decode_start.elapsed(), is_svg);
        
        // 4. Resize or Crop
        let resize_start = Instant::now();
        let gravity = gravity_str
            .as_deref()
            .and_then(Gravity::from_str)
            .unwrap_or_default();

        let img = match (target_w, target_h, crop_enabled) {
            // Crop mode: resize to cover, then crop to exact size
            (Some(w), Some(h), true) => {
                info!("Crop mode: {}x{} gravity={:?}", w, h, gravity);
                resize_crop(img, w, h, gravity)
            }
            // Non-crop: resize with aspect ratio preservation
            (Some(w), Some(h), false) => {
                img.resize_exact(w, h, FilterType::Lanczos3)
            }
            (Some(w), None, _) => {
                img.resize(w, u32::MAX, FilterType::Lanczos3)
            }
            (None, Some(h), _) => {
                img.resize(u32::MAX, h, FilterType::Lanczos3)
            }
            (None, None, _) => img,
        };
        info!("Resize/Crop time: {:.2?}", resize_start.elapsed());

        // 5. Blur (if requested)
        let img = if let Some(sigma) = blur_sigma {
            if sigma > 0.0 {
                let blur_start = Instant::now();
                let sigma = sigma.clamp(0.1, 100.0);
                let blurred = img.blur(sigma);
                info!("Blur time (sigma={}): {:.2?}", sigma, blur_start.elapsed());
                blurred
            } else {
                img
            }
        } else {
            img
        };

        // 6. Apply watermark (if specified)
        let img = if let Some(wm_bytes) = watermark_bytes {
            let wm_start = Instant::now();
            
            let wm_image = image::load_from_memory(&wm_bytes)?;
            let wm_gravity = wm_gravity_str
                .as_deref()
                .and_then(Gravity::from_str)
                .unwrap_or(Gravity::SouthEast);

            let config = WatermarkConfig {
                image: wm_image,
                opacity: wm_opacity.unwrap_or(1.0),
                gravity: wm_gravity,
                scale: wm_scale,
                padding: wm_padding.unwrap_or(10),
            };

            let result = apply_watermark(img, config);
            info!("Watermark time: {:.2?}", wm_start.elapsed());
            result
        } else {
            img
        };

        // 7. Encode
        let encode_start = Instant::now();
        
        let (data, content_type) = if format_param == ImageFormat::Avif {
            use ravif::*;
            use rgb::FromSlice;
            
            let width = img.width() as usize;
            let height = img.height() as usize;
            let rgba = img.to_rgba8();
            
            let pixels: &[rgb::RGBA8] = rgba.as_rgba();
            let img_ref = imgref::Img::new(pixels, width, height);
            
            let encoder = Encoder::new()
                .with_quality(quality as f32)
                .with_speed(6);
            
            let result = encoder.encode_rgba(img_ref)
                .map_err(|e| AppError::ImageError(image::ImageError::IoError(
                    std::io::Error::new(std::io::ErrorKind::Other, e.to_string())
                )))?;
            
            info!("AVIF encoded: {} bytes", result.avif_file.len());
            info!("Encode time (AVIF): {:.2?}", encode_start.elapsed());
            (result.avif_file, "image/avif".to_string())

        } else {
             let mut buffer = Cursor::new(Vec::new());
             let c_type = match format_param {
                ImageFormat::WebP => {
                    img.write_to(&mut buffer, image::ImageFormat::WebP)?;
                    "image/webp"
                },
                ImageFormat::Png => {
                    img.write_to(&mut buffer, image::ImageFormat::Png)?;
                    "image/png"
                },
                ImageFormat::Jpeg => {
                    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buffer, quality);
                    encoder.encode_image(&img)?;
                    "image/jpeg"
                },
                _ => {
                    img.write_to(&mut buffer, image::ImageFormat::WebP)?;
                    "image/webp"
                },
            };
            info!("Encode time: {:.2?}", encode_start.elapsed());
            (buffer.into_inner(), c_type.to_string())
        };
        
        Ok::<(Vec<u8>, String), AppError>((data, content_type))
    })
    .await
    .map_err(|e| AppError::ImageError(image::ImageError::IoError(std::io::Error::new(std::io::ErrorKind::Other, e))))??;

    info!("Total processing time: {:.2?}", total_start.elapsed());
    Ok(result)
}

