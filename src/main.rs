mod cache;
mod crop;
mod error;
mod handlers;
mod params;
mod processor;
mod signing;
mod state;
mod watermark;

use axum::{routing::get, Router};
use std::net::SocketAddr;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use crate::state::AppState;

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info,tower_http=debug")))
        .init();

    // Limit concurrency to number of logical CPUs
    let parallelism = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let state = AppState::new(parallelism);
    println!("Initialize limit processing to {} concurrent tasks", parallelism);

    let app = Router::new()
        .route("/health", get(|| async { "OK" }))
        .route("/process", get(handlers::process_image_handler))
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    println!("Listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

