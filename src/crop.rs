//! Smart Crop module with gravity-based positioning.
//!
//! Provides intelligent cropping with anchor points (gravity).

use image::{DynamicImage, GenericImageView};

/// Gravity/anchor point for cropping
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Gravity {
    #[default]
    Center,
    North,
    South,
    East,
    West,
    NorthEast,
    NorthWest,
    SouthEast,
    SouthWest,
    // Future: Smart (face detection)
}

impl Gravity {
    /// Parse gravity from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "center" | "c" | "ce" => Some(Self::Center),
            "north" | "n" | "top" => Some(Self::North),
            "south" | "s" | "bottom" => Some(Self::South),
            "east" | "e" | "right" => Some(Self::East),
            "west" | "w" | "left" => Some(Self::West),
            "northeast" | "ne" | "topright" => Some(Self::NorthEast),
            "northwest" | "nw" | "topleft" => Some(Self::NorthWest),
            "southeast" | "se" | "bottomright" => Some(Self::SouthEast),
            "southwest" | "sw" | "bottomleft" => Some(Self::SouthWest),
            _ => None,
        }
    }
}

/// Calculate the crop region based on gravity
///
/// Returns (x, y) offset for the crop
fn calculate_crop_offset(
    img_width: u32,
    img_height: u32,
    crop_width: u32,
    crop_height: u32,
    gravity: Gravity,
) -> (u32, u32) {
    let max_x = img_width.saturating_sub(crop_width);
    let max_y = img_height.saturating_sub(crop_height);

    match gravity {
        Gravity::Center => (max_x / 2, max_y / 2),
        Gravity::North => (max_x / 2, 0),
        Gravity::South => (max_x / 2, max_y),
        Gravity::East => (max_x, max_y / 2),
        Gravity::West => (0, max_y / 2),
        Gravity::NorthEast => (max_x, 0),
        Gravity::NorthWest => (0, 0),
        Gravity::SouthEast => (max_x, max_y),
        Gravity::SouthWest => (0, max_y),
    }
}

/// Resize and crop image to exact dimensions using gravity for positioning.
///
/// This first scales the image to cover the target size (maintaining aspect ratio),
/// then crops to the exact dimensions using the gravity anchor.
pub fn resize_crop(
    img: DynamicImage,
    target_width: u32,
    target_height: u32,
    gravity: Gravity,
) -> DynamicImage {
    let (orig_width, orig_height) = img.dimensions();

    // Calculate scale to cover target size
    let scale_w = target_width as f64 / orig_width as f64;
    let scale_h = target_height as f64 / orig_height as f64;
    let scale = scale_w.max(scale_h);

    // Calculate intermediate size (covers target)
    let intermediate_width = (orig_width as f64 * scale).ceil() as u32;
    let intermediate_height = (orig_height as f64 * scale).ceil() as u32;

    // Resize to cover
    let resized = img.resize_exact(
        intermediate_width.max(target_width),
        intermediate_height.max(target_height),
        image::imageops::FilterType::Lanczos3,
    );

    // Calculate crop offset based on gravity
    let (crop_x, crop_y) = calculate_crop_offset(
        resized.width(),
        resized.height(),
        target_width,
        target_height,
        gravity,
    );

    // Crop to exact size
    resized.crop_imm(crop_x, crop_y, target_width, target_height)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gravity_from_str() {
        assert_eq!(Gravity::from_str("center"), Some(Gravity::Center));
        assert_eq!(Gravity::from_str("c"), Some(Gravity::Center));
        assert_eq!(Gravity::from_str("north"), Some(Gravity::North));
        assert_eq!(Gravity::from_str("top"), Some(Gravity::North));
        assert_eq!(Gravity::from_str("southeast"), Some(Gravity::SouthEast));
        assert_eq!(Gravity::from_str("se"), Some(Gravity::SouthEast));
        assert_eq!(Gravity::from_str("bottomright"), Some(Gravity::SouthEast));
        assert_eq!(Gravity::from_str("invalid"), None);
    }

    #[test]
    fn test_calculate_crop_offset_center() {
        let (x, y) = calculate_crop_offset(800, 600, 400, 300, Gravity::Center);
        assert_eq!(x, 200); // (800-400)/2
        assert_eq!(y, 150); // (600-300)/2
    }

    #[test]
    fn test_calculate_crop_offset_corners() {
        // NorthWest (top-left)
        let (x, y) = calculate_crop_offset(800, 600, 400, 300, Gravity::NorthWest);
        assert_eq!((x, y), (0, 0));

        // SouthEast (bottom-right)
        let (x, y) = calculate_crop_offset(800, 600, 400, 300, Gravity::SouthEast);
        assert_eq!((x, y), (400, 300));
    }

    #[test]
    fn test_resize_crop_landscape_to_square() {
        // Create a simple 800x400 image
        let img = DynamicImage::new_rgb8(800, 400);
        
        // Crop to 200x200 square from center
        let result = resize_crop(img, 200, 200, Gravity::Center);
        
        assert_eq!(result.width(), 200);
        assert_eq!(result.height(), 200);
    }

    #[test]
    fn test_resize_crop_portrait_to_landscape() {
        let img = DynamicImage::new_rgb8(400, 800);
        
        let result = resize_crop(img, 300, 200, Gravity::North);
        
        assert_eq!(result.width(), 300);
        assert_eq!(result.height(), 200);
    }
}
