//! Download cache for source images and watermarks.
//!
//! Uses an in-memory LRU cache backed by moka (high-performance concurrent cache).
//! This avoids re-downloading the same URLs repeatedly.

use bytes::Bytes;
use moka::future::Cache;
use std::sync::Arc;
use std::time::Duration;
use tracing::info;

/// Configuration for the download cache
#[derive(Clone)]
pub struct CacheConfig {
    /// Maximum number of entries
    pub max_entries: u64,
    /// Time-to-live for cached entries
    pub ttl: Duration,
    /// Maximum size per entry in bytes (to avoid caching huge files)
    pub max_entry_size: usize,
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            max_entries: 1000,
            ttl: Duration::from_secs(3600), // 1 hour
            max_entry_size: 50 * 1024 * 1024, // 50MB max per entry
        }
    }
}

/// Thread-safe download cache
#[derive(Clone)]
pub struct DownloadCache {
    cache: Cache<String, Arc<Bytes>>,
    max_entry_size: usize,
}

impl DownloadCache {
    /// Create a new download cache with the given configuration
    pub fn new(config: CacheConfig) -> Self {
        let cache = Cache::builder()
            .max_capacity(config.max_entries)
            .time_to_live(config.ttl)
            .build();

        Self {
            cache,
            max_entry_size: config.max_entry_size,
        }
    }

    /// Get or fetch a URL, using cache if available
    pub async fn get_or_fetch(&self, url: &str) -> Result<Bytes, reqwest::Error> {
        // Check cache first
        if let Some(cached) = self.cache.get(url).await {
            info!("Cache HIT: {}", url);
            return Ok((*cached).clone());
        }

        info!("Cache MISS: {}", url);
        
        // Fetch from network
        let bytes = reqwest::get(url).await?.bytes().await?;

        // Only cache if under size limit
        if bytes.len() <= self.max_entry_size {
            self.cache.insert(url.to_string(), Arc::new(bytes.clone())).await;
            info!("Cached {} ({} bytes)", url, bytes.len());
        } else {
            info!("Skipped caching {} ({} bytes > {} max)", url, bytes.len(), self.max_entry_size);
        }

        Ok(bytes)
    }

    /// Get cache statistics
    pub fn stats(&self) -> CacheStats {
        CacheStats {
            entry_count: self.cache.entry_count(),
            weighted_size: self.cache.weighted_size(),
        }
    }

    /// Invalidate a specific URL
    pub async fn invalidate(&self, url: &str) {
        self.cache.invalidate(url).await;
    }

    /// Clear all cached entries
    pub fn clear(&self) {
        self.cache.invalidate_all();
    }
}

impl Default for DownloadCache {
    fn default() -> Self {
        Self::new(CacheConfig::default())
    }
}

/// Cache statistics
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct CacheStats {
    pub entry_count: u64,
    pub weighted_size: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_config_default() {
        let config = CacheConfig::default();
        assert_eq!(config.max_entries, 1000);
        assert_eq!(config.ttl, Duration::from_secs(3600));
        assert_eq!(config.max_entry_size, 50 * 1024 * 1024);
    }

    #[test]
    fn test_cache_creation() {
        let cache = DownloadCache::default();
        let stats = cache.stats();
        assert_eq!(stats.entry_count, 0);
    }

    #[tokio::test]
    async fn test_cache_invalidate() {
        let cache = DownloadCache::default();
        
        // Manually insert something
        cache.cache.insert("test-url".to_string(), Arc::new(Bytes::from("test"))).await;
        assert_eq!(cache.cache.entry_count(), 1);
        
        // Invalidate
        cache.invalidate("test-url").await;
        
        // Need to run maintenance to actually remove
        cache.cache.run_pending_tasks().await;
        assert!(cache.cache.get("test-url").await.is_none());
    }

    #[test]
    fn test_cache_clear() {
        let cache = DownloadCache::default();
        cache.clear();
        assert_eq!(cache.stats().entry_count, 0);
    }
}
