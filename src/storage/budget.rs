use crate::storage::engine::StorageEngine;
use crate::storage::types::Result;
use fjall::Config;
use std::path::Path;

impl StorageEngine {
    pub fn open_with_budget<P: AsRef<Path>>(path: P, max_ram_mb: u64) -> Result<Self> {
        let cache_bytes = (max_ram_mb.max(64) / 2) * 1024 * 1024;
        let keyspace = Config::new(path).cache_size(cache_bytes).open()?;
        Ok(Self { keyspace })
    }
}
