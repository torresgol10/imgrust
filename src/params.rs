use serde::Deserialize;

#[derive(Debug, Deserialize, Clone, Copy, PartialEq)]
pub enum ImageFormat {
    #[serde(rename = "webp")]
    WebP,
    #[serde(rename = "avif")]
    Avif,
    #[serde(rename = "png")]
    Png,
    #[serde(rename = "jpg", alias = "jpeg")]
    Jpeg,
}

#[derive(Debug, Deserialize)]
pub struct ProcessParams {
    pub url: String,
    pub w: Option<u32>,
    pub h: Option<u32>,
    pub q: Option<u8>,                  // Quality 1-100
    pub format: Option<ImageFormat>,
    pub blur: Option<f32>,              // Gaussian blur sigma
    
    // Crop parameters
    pub crop: Option<bool>,             // Enable crop mode
    pub gravity: Option<String>,        // Gravity/anchor: center, north, southeast, etc.
    
    // Watermark parameters
    pub wm_url: Option<String>,         // Watermark image URL
    pub wm_opacity: Option<f32>,        // Watermark opacity (0.0 - 1.0)
    pub wm_gravity: Option<String>,     // Watermark position
    pub wm_scale: Option<f32>,          // Watermark scale relative to image
    pub wm_padding: Option<u32>,        // Watermark padding from edges
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_params(query: &str) -> Result<ProcessParams, serde_urlencoded::de::Error> {
        serde_urlencoded::from_str(query)
    }

    #[test]
    fn test_parse_minimal_params() {
        let params = parse_params("url=https://example.com/image.jpg").unwrap();
        assert_eq!(params.url, "https://example.com/image.jpg");
        assert!(params.w.is_none());
        assert!(params.h.is_none());
        assert!(params.q.is_none());
        assert!(params.format.is_none());
    }

    #[test]
    fn test_parse_full_params() {
        let params = parse_params("url=https://example.com/image.jpg&w=800&h=600&q=85&format=webp").unwrap();
        assert_eq!(params.url, "https://example.com/image.jpg");
        assert_eq!(params.w, Some(800));
        assert_eq!(params.h, Some(600));
        assert_eq!(params.q, Some(85));
        assert_eq!(params.format, Some(ImageFormat::WebP));
    }

    #[test]
    fn test_parse_format_webp() {
        let params = parse_params("url=test&format=webp").unwrap();
        assert_eq!(params.format, Some(ImageFormat::WebP));
    }

    #[test]
    fn test_parse_format_avif() {
        let params = parse_params("url=test&format=avif").unwrap();
        assert_eq!(params.format, Some(ImageFormat::Avif));
    }

    #[test]
    fn test_parse_format_png() {
        let params = parse_params("url=test&format=png").unwrap();
        assert_eq!(params.format, Some(ImageFormat::Png));
    }

    #[test]
    fn test_parse_format_jpeg_alias() {
        // Both "jpg" and "jpeg" should work
        let params1 = parse_params("url=test&format=jpg").unwrap();
        let params2 = parse_params("url=test&format=jpeg").unwrap();
        assert_eq!(params1.format, Some(ImageFormat::Jpeg));
        assert_eq!(params2.format, Some(ImageFormat::Jpeg));
    }

    #[test]
    fn test_parse_width_only() {
        let params = parse_params("url=test&w=400").unwrap();
        assert_eq!(params.w, Some(400));
        assert!(params.h.is_none());
    }

    #[test]
    fn test_parse_height_only() {
        let params = parse_params("url=test&h=300").unwrap();
        assert!(params.w.is_none());
        assert_eq!(params.h, Some(300));
    }
}
