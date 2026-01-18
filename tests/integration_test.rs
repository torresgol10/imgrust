use axum::{
    body::Body,
    http::{header, Request, StatusCode},
    routing::get,
    Router,
};
use http_body_util::BodyExt;
use tower::ServiceExt;

use image_service::{handlers::process_image_handler, state::AppState};

/// Create a test app instance
fn create_test_app() -> Router {
    let parallelism = 2;
    let state = AppState::new(parallelism);

    Router::new()
        .route("/health", get(|| async { "OK" }))
        .route("/process", get(process_image_handler))
        .with_state(state)
}

#[tokio::test]
async fn test_health_endpoint() {
    let app = create_test_app();

    let response = app
        .oneshot(Request::builder().uri("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&body[..], b"OK");
}

#[tokio::test]
async fn test_process_missing_url() {
    let app = create_test_app();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/process")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    // Missing url parameter should return 400
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_process_empty_url() {
    let app = create_test_app();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/process?url=")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    // Empty url should return 400
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_process_invalid_url() {
    let app = create_test_app();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/process?url=not-a-valid-url")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    // Invalid URL should return 502 (network error)
    assert_eq!(response.status(), StatusCode::BAD_GATEWAY);
}

#[tokio::test]
async fn test_response_includes_cache_headers() {
    let app = create_test_app();

    // Use a real small image URL for this test
    let response = app
        .oneshot(
            Request::builder()
                .uri("/process?url=https://via.placeholder.com/1x1.png&format=png")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    if response.status() == StatusCode::OK {
        // Check Cache-Control header
        let cache_control = response.headers().get(header::CACHE_CONTROL);
        assert!(cache_control.is_some());
        assert!(cache_control.unwrap().to_str().unwrap().contains("max-age=31536000"));

        // Check ETag header is present
        let etag = response.headers().get(header::ETAG);
        assert!(etag.is_some());
        let etag_value = etag.unwrap().to_str().unwrap();
        assert!(etag_value.starts_with('"'));
        assert!(etag_value.ends_with('"'));
    }
}

#[tokio::test]
async fn test_etag_304_response() {
    let app = create_test_app();

    // First request - get the ETag
    let first_response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/process?url=https://via.placeholder.com/1x1.png&format=png")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    if first_response.status() != StatusCode::OK {
        // Skip test if external URL is not reachable
        return;
    }

    let etag = first_response
        .headers()
        .get(header::ETAG)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();

    // Second request with If-None-Match header
    let second_response = app
        .oneshot(
            Request::builder()
                .uri("/process?url=https://via.placeholder.com/1x1.png&format=png")
                .header(header::IF_NONE_MATCH, &etag)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(second_response.status(), StatusCode::NOT_MODIFIED);

    // Body should be empty for 304
    let body = second_response.into_body().collect().await.unwrap().to_bytes();
    assert!(body.is_empty());
}
