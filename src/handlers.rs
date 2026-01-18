use axum::{
    extract::{Query, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::IntoResponse,
};
use xxhash_rust::xxh3::xxh3_64;

use crate::{error::AppError, params::{ImageFormat, ProcessParams}, processor::process_image, state::AppState};

/// Generate an ETag from image data using xxHash (fast, non-cryptographic)
fn generate_etag(data: &[u8]) -> String {
    let hash = xxh3_64(data);
    format!("\"{:x}\"", hash)
}

/// Check if client's If-None-Match header matches our ETag
fn etag_matches(request_headers: &HeaderMap, etag: &str) -> bool {
    request_headers
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
        .map(|client_etag| {
            // Handle both exact match and wildcard
            client_etag == "*" || client_etag == etag || client_etag.contains(etag)
        })
        .unwrap_or(false)
}

/// Detect the best image format based on the Accept header.
/// Priority: WebP (fast + good compression) > AVIF (slow but best compression) > JPEG (fallback)
fn detect_format_from_accept(headers: &HeaderMap) -> ImageFormat {
    let accept = headers
        .get(header::ACCEPT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    // WebP is preferred: fast encoding with excellent compression
    if accept.contains("image/webp") {
        return ImageFormat::WebP;
    }
    
    // AVIF only if browser supports it but not WebP (rare case)
    // In practice, browsers that support AVIF also support WebP
    if accept.contains("image/avif") {
        return ImageFormat::Avif;
    }

    // Fallback: JPEG for maximum compatibility
    ImageFormat::Jpeg
}

pub async fn process_image_handler(
    State(state): State<AppState>,
    request_headers: HeaderMap,
    Query(mut params): Query<ProcessParams>,
) -> Result<impl IntoResponse, AppError> {
    if params.url.is_empty() {
        return Err(AppError::ValidationError("URL parameter is required".into()));
    }

    // Auto-detect format if not explicitly specified
    if params.format.is_none() {
        params.format = Some(detect_format_from_accept(&request_headers));
    }

    // Acquire a permit. If more tasks than CPUs are running, this waits (non-blocking).
    let _permit = state.cpu_semaphore.acquire().await
        .map_err(|_| AppError::ValidationError("Server overloaded".to_string()))?;

    let (data, content_type) = process_image(params, &state.download_cache).await?;

    // Generate ETag from processed image content
    let etag = generate_etag(&data);

    // Check if client already has this version
    if etag_matches(&request_headers, &etag) {
        let mut headers = HeaderMap::new();
        headers.insert(header::ETAG, etag.parse().unwrap());
        headers.insert(
            header::CACHE_CONTROL,
            "public, max-age=31536000, immutable".parse().unwrap(),
        );
        // Vary header is critical for CDNs to cache different formats separately
        headers.insert(header::VARY, "Accept".parse().unwrap());
        return Ok((StatusCode::NOT_MODIFIED, headers, Vec::new()));
    }

    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, content_type.parse().unwrap());
    headers.insert(header::ETAG, HeaderValue::from_str(&etag).unwrap());
    headers.insert(
        header::CACHE_CONTROL,
        "public, max-age=31536000, immutable".parse().unwrap(),
    );
    // Vary header tells CDNs to cache different versions based on Accept header
    headers.insert(header::VARY, "Accept".parse().unwrap());

    Ok((StatusCode::OK, headers, data))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_etag_format() {
        let data = b"hello world";
        let etag = generate_etag(data);
        
        // ETag should be quoted hex string
        assert!(etag.starts_with('"'));
        assert!(etag.ends_with('"'));
        
        // Should be valid hex inside quotes
        let inner = &etag[1..etag.len()-1];
        assert!(inner.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn test_generate_etag_deterministic() {
        let data = b"test data";
        let etag1 = generate_etag(data);
        let etag2 = generate_etag(data);
        
        assert_eq!(etag1, etag2, "Same data should produce same ETag");
    }

    #[test]
    fn test_generate_etag_different_for_different_data() {
        let etag1 = generate_etag(b"data1");
        let etag2 = generate_etag(b"data2");
        
        assert_ne!(etag1, etag2, "Different data should produce different ETags");
    }

    #[test]
    fn test_etag_matches_exact_match() {
        let mut headers = HeaderMap::new();
        headers.insert(header::IF_NONE_MATCH, "\"abc123\"".parse().unwrap());
        
        assert!(etag_matches(&headers, "\"abc123\""));
        assert!(!etag_matches(&headers, "\"different\""));
    }

    #[test]
    fn test_etag_matches_wildcard() {
        let mut headers = HeaderMap::new();
        headers.insert(header::IF_NONE_MATCH, "*".parse().unwrap());
        
        assert!(etag_matches(&headers, "\"any-etag\""));
    }

    #[test]
    fn test_etag_matches_no_header() {
        let headers = HeaderMap::new();
        
        assert!(!etag_matches(&headers, "\"abc123\""));
    }

    #[test]
    fn test_etag_matches_multiple_etags() {
        let mut headers = HeaderMap::new();
        // HTTP allows comma-separated ETags
        headers.insert(header::IF_NONE_MATCH, "\"etag1\", \"etag2\", \"etag3\"".parse().unwrap());
        
        assert!(etag_matches(&headers, "\"etag2\""));
        assert!(!etag_matches(&headers, "\"etag4\""));
    }

    // Auto-format detection tests
    #[test]
    fn test_detect_format_webp_preferred() {
        let mut headers = HeaderMap::new();
        // Chrome-like Accept header with both webp and avif
        headers.insert(header::ACCEPT, "image/avif,image/webp,image/apng,image/*,*/*;q=0.8".parse().unwrap());
        
        // WebP should be preferred over AVIF (faster encoding)
        assert_eq!(detect_format_from_accept(&headers), ImageFormat::WebP);
    }

    #[test]
    fn test_detect_format_webp_only() {
        let mut headers = HeaderMap::new();
        headers.insert(header::ACCEPT, "image/webp,image/*".parse().unwrap());
        
        assert_eq!(detect_format_from_accept(&headers), ImageFormat::WebP);
    }

    #[test]
    fn test_detect_format_avif_when_no_webp() {
        let mut headers = HeaderMap::new();
        // Hypothetical browser that supports AVIF but not WebP
        headers.insert(header::ACCEPT, "image/avif,image/png,image/*".parse().unwrap());
        
        assert_eq!(detect_format_from_accept(&headers), ImageFormat::Avif);
    }

    #[test]
    fn test_detect_format_jpeg_fallback() {
        let mut headers = HeaderMap::new();
        // Old browser with no modern format support
        headers.insert(header::ACCEPT, "image/png,image/jpeg,image/*".parse().unwrap());
        
        assert_eq!(detect_format_from_accept(&headers), ImageFormat::Jpeg);
    }

    #[test]
    fn test_detect_format_no_accept_header() {
        let headers = HeaderMap::new();
        
        // Should fallback to JPEG for maximum compatibility
        assert_eq!(detect_format_from_accept(&headers), ImageFormat::Jpeg);
    }

    #[test]
    fn test_detect_format_wildcard_accept() {
        let mut headers = HeaderMap::new();
        headers.insert(header::ACCEPT, "*/*".parse().unwrap());
        
        // Wildcard doesn't specify webp/avif, so fallback to JPEG
        assert_eq!(detect_format_from_accept(&headers), ImageFormat::Jpeg);
    }
}
