use crate::cluster::manager::ClusterManager;
use crate::cluster::types::{ClusterStatus, Result};
use std::time::Duration;

impl ClusterManager {
    pub fn idle_inactive_clusters(&mut self, max_idle: Duration) -> Result<Vec<String>> {
        let to_idle: Vec<String> = self
            .clusters
            .iter()
            .filter(|(_, node)| {
                node.status == ClusterStatus::Active && node.last_accessed.elapsed() >= max_idle
            })
            .map(|(id, _)| id.clone())
            .collect();

        for id in &to_idle {
            self.idle_cluster(id)?;
        }
        Ok(to_idle)
    }
}
