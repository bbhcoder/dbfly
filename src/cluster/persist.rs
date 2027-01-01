use crate::binding::BindingRegistry;
use crate::cluster::manager::ClusterManager;
use crate::cluster::node::ClusterNode;
use crate::cluster::types::{ClusterError, ClusterStatus, Result};
use crate::storage::StorageError;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct ClusterSnapshot {
    id: String,
    status: ClusterStatus,
    cache_capacity: u64,
    registry: BindingRegistry,
}

impl ClusterManager {
    pub fn persist_cluster(&self, id: &str) -> Result<()> {
        let node = self
            .clusters
            .get(id)
            .ok_or_else(|| ClusterError::NotFound(id.to_string()))?;
        let snap = ClusterSnapshot {
            id: node.id.clone(),
            status: node.status,
            cache_capacity: node.cache_capacity,
            registry: node.registry.clone(),
        };
        let bytes = bincode::serialize(&snap).map_err(StorageError::Codec)?;
        self.engine.save_meta(id, &bytes)?;
        Ok(())
    }

    pub fn restore_all(&mut self) -> Result<usize> {
        let entries = self.engine.load_all_meta()?;
        let mut count = 0;
        for (_, bytes) in entries {
            let snap: ClusterSnapshot =
                bincode::deserialize(&bytes).map_err(StorageError::Codec)?;
            let node = ClusterNode::from_restored(
                snap.id.clone(),
                snap.status,
                snap.registry,
                snap.cache_capacity,
            );
            self.clusters.insert(snap.id, node);
            count += 1;
        }
        Ok(count)
    }
}
