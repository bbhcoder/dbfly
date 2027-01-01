use crate::binding::BindingRegistry;
use crate::cluster::cache::ClusterCache;
use crate::cluster::types::{ClusterError, ClusterStatus, Result};
use std::time::Instant;

pub struct ClusterNode {
    pub id: String,
    pub status: ClusterStatus,
    pub registry: BindingRegistry,
    pub cache: Option<ClusterCache>,
    pub cache_capacity: u64,
    pub last_accessed: Instant,
}

impl ClusterNode {
    pub fn new(id: &str, cache_capacity: u64) -> Self {
        Self {
            id: id.to_string(),
            status: ClusterStatus::Active,
            registry: BindingRegistry::new(),
            cache: Some(ClusterCache::new(cache_capacity)),
            cache_capacity,
            last_accessed: Instant::now(),
        }
    }

    pub fn from_restored(
        id: String,
        status: ClusterStatus,
        registry: BindingRegistry,
        cache_capacity: u64,
    ) -> Self {
        let cache = if status == ClusterStatus::Active {
            Some(ClusterCache::new(cache_capacity))
        } else {
            None
        };
        Self {
            id,
            status,
            registry,
            cache,
            cache_capacity,
            last_accessed: Instant::now(),
        }
    }

    pub fn idle(&mut self) {
        if let Some(cache) = self.cache.take() {
            cache.clear();
        }
        self.status = ClusterStatus::Idle;
    }

    pub fn disable(&mut self) {
        if let Some(cache) = self.cache.take() {
            cache.clear();
        }
        self.status = ClusterStatus::Disabled;
    }

    pub fn enable(&mut self) {
        if self.cache.is_none() {
            self.cache = Some(ClusterCache::new(self.cache_capacity));
        }
        self.status = ClusterStatus::Active;
        self.last_accessed = Instant::now();
    }

    pub fn ensure_awake(&mut self) -> Result<&ClusterCache> {
        match self.status {
            ClusterStatus::Disabled => Err(ClusterError::Disabled(self.id.clone())),
            ClusterStatus::Idle => {
                self.enable();
                Ok(self.cache.as_ref().unwrap())
            }
            ClusterStatus::Active => {
                self.last_accessed = Instant::now();
                Ok(self.cache.as_ref().unwrap())
            }
        }
    }

    pub fn cache_entries(&self) -> u64 {
        self.cache.as_ref().map_or(0, |c| c.total_entries())
    }
}
