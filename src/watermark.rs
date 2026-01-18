//! Watermark overlay module.
//!
//! Applies watermark images with configurable position, opacity, and scale.

use image::{DynamicImage, GenericImage, GenericImageView, Rgba};
use crate::crop::Gravity;

/// Watermark configuration
pub struct WatermarkConfig {
    /// Watermark image
    pub image: DynamicImage,
    /// Opacity (0.0 = transparent, 1.0 = opaque)
    pub opacity: f32,
    /// Position gravity
    pub gravity: Gravity,
    /// Scale relative to main image (0.0-1.0)
    pub scale: Option<f32>,
    /// Padding from edges in pixels
    pub padding: u32,
}

impl Default for WatermarkConfig {
    fn default() -> Self {
        Self {
            image: DynamicImage::new_rgba8(1, 1),
            opacity: 1.0,
            gravity: Gravity::SouthEast,
            scale: None,
            padding: 10,
        }
    }
}

/// Calculate watermark position based on gravity
fn calculate_position(
    img_width: u32,
    img_height: u32,
    wm_width: u32,
    wm_height: u32,
    gravity: Gravity,
    padding: u32,
) -> (i64, i64) {
    let max_x = (img_width.saturating_sub(wm_width).saturating_sub(padding * 2)) as i64;
    let max_y = (img_height.saturating_sub(wm_height).saturating_sub(padding * 2)) as i64;
    let padding = padding as i64;

    match gravity {
        Gravity::Center => (max_x / 2 + padding, max_y / 2 + padding),
        Gravity::North => (max_x / 2 + padding, padding),
        Gravity::South => (max_x / 2 + padding, max_y + padding),
        Gravity::East => (max_x + padding, max_y / 2 + padding),
        Gravity::West => (padding, max_y / 2 + padding),
        Gravity::NorthEast => (max_x + padding, padding),
        Gravity::NorthWest => (padding, padding),
        Gravity::SouthEast => (max_x + padding, max_y + padding),
        Gravity::SouthWest => (padding, max_y + padding),
    }
}

/// Apply watermark to an image
pub fn apply_watermark(mut base: DynamicImage, config: WatermarkConfig) -> DynamicImage {
    let (base_width, base_height) = base.dimensions();
    
    // Scale watermark if requested
    let watermark = if let Some(scale) = config.scale {
        let scale = scale.clamp(0.01, 1.0);
        let new_width = (base_width as f32 * scale) as u32;
        let aspect = config.image.height() as f32 / config.image.width() as f32;
        let new_height = (new_width as f32 * aspect) as u32;
        config.image.resize(new_width.max(1), new_height.max(1), image::imageops::FilterType::Lanczos3)
    } else {
        config.image
    };

    let (wm_width, wm_height) = watermark.dimensions();
    
    // Check if watermark fits
    if wm_width > base_width || wm_height > base_height {
        // Watermark too large, skip
        return base;
    }

    // Calculate position
    let (pos_x, pos_y) = calculate_position(
        base_width,
        base_height,
        wm_width,
        wm_height,
        config.gravity,
        config.padding,
    );

    // Clamp position to valid range
    let pos_x = pos_x.max(0) as u32;
    let pos_y = pos_y.max(0) as u32;

    // Get watermark as RGBA
    let watermark_rgba = watermark.to_rgba8();
    let opacity = config.opacity.clamp(0.0, 1.0);

    // Blend watermark onto base image
    for (wm_x, wm_y, wm_pixel) in watermark_rgba.enumerate_pixels() {
        let base_x = pos_x + wm_x;
        let base_y = pos_y + wm_y;

        if base_x < base_width && base_y < base_height {
            let base_pixel = base.get_pixel(base_x, base_y);
            let blended = blend_pixels(base_pixel, *wm_pixel, opacity);
            base.put_pixel(base_x, base_y, blended);
        }
    }

    base
}

/// Alpha blend two pixels with additional opacity
fn blend_pixels(base: Rgba<u8>, overlay: Rgba<u8>, opacity: f32) -> Rgba<u8> {
    let overlay_alpha = (overlay[3] as f32 / 255.0) * opacity;
    let base_alpha = base[3] as f32 / 255.0;
    
    // Standard alpha compositing
    let out_alpha = overlay_alpha + base_alpha * (1.0 - overlay_alpha);
    
    if out_alpha < 0.001 {
        return Rgba([0, 0, 0, 0]);
    }

    let blend = |b: u8, o: u8| -> u8 {
        let b = b as f32;
        let o = o as f32;
        let result = (o * overlay_alpha + b * base_alpha * (1.0 - overlay_alpha)) / out_alpha;
        result.round().clamp(0.0, 255.0) as u8
    };

    Rgba([
        blend(base[0], overlay[0]),
        blend(base[1], overlay[1]),
        blend(base[2], overlay[2]),
        (out_alpha * 255.0).round() as u8,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_position_southeast() {
        // 800x600 image, 100x50 watermark, southeast with 10px padding
        let (x, y) = calculate_position(800, 600, 100, 50, Gravity::SouthEast, 10);
        // x: 800 - 100 - 20 + 10 = 690
        // y: 600 - 50 - 20 + 10 = 540
        assert_eq!(x, 690);
        assert_eq!(y, 540);
    }

    #[test]
    fn test_calculate_position_northwest() {
        let (x, y) = calculate_position(800, 600, 100, 50, Gravity::NorthWest, 10);
        assert_eq!(x, 10);
        assert_eq!(y, 10);
    }

    #[test]
    fn test_blend_pixels_full_opacity() {
        let base = Rgba([100, 100, 100, 255]);
        let overlay = Rgba([200, 200, 200, 255]);
        
        let result = blend_pixels(base, overlay, 1.0);
        
        // Full opacity overlay should completely replace base
        assert_eq!(result[0], 200);
        assert_eq!(result[1], 200);
        assert_eq!(result[2], 200);
    }

    #[test]
    fn test_blend_pixels_half_opacity() {
        let base = Rgba([0, 0, 0, 255]);
        let overlay = Rgba([200, 200, 200, 255]);
        
        let result = blend_pixels(base, overlay, 0.5);
        
        // Should be roughly half way
        assert!(result[0] > 90 && result[0] < 110);
    }

    #[test]
    fn test_apply_watermark_creates_valid_image() {
        let base = DynamicImage::new_rgb8(400, 300);
        let watermark = DynamicImage::new_rgba8(50, 50);
        
        let config = WatermarkConfig {
            image: watermark,
            opacity: 0.5,
            gravity: Gravity::SouthEast,
            scale: None,
            padding: 10,
        };
        
        let result = apply_watermark(base, config);
        
        assert_eq!(result.width(), 400);
        assert_eq!(result.height(), 300);
    }
}
