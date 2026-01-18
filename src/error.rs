use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Image processing error: {0}")]
    ImageError(#[from] image::ImageError),
    #[error("Network error: {0}")]
    NetworkError(#[from] reqwest::Error),
    #[error("Invalid parameters: {0}")]
    ValidationError(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            AppError::ImageError(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
            AppError::NetworkError(e) => (StatusCode::BAD_GATEWAY, e.to_string()),
            AppError::ValidationError(e) => (StatusCode::BAD_REQUEST, e.to_string()),
        };

        (status, error_message).into_response()
    }
}
