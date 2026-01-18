use std::sync::Arc;
use tokio::sync::Semaphore;
use crate::cache::DownloadCache;

#[derive(Clone)]
pub struct AppState {
    pub cpu_semaphore: Arc<Semaphore>,
    pub download_cache: DownloadCache,
}

impl AppState {
    pub fn new(concurrency: usize) -> Self {
        Self {
            cpu_semaphore: Arc::new(Semaphore::new(concurrency)),
            download_cache: DownloadCache::default(),
        }
    }
}

