use crate::binding::BindingRegistry;
use crate::cluster::node::ClusterNode;
use crate::cluster::types::{ClusterError, ClusterStatus, Result};
use crate::storage::{FieldId, StorageEngine, TableId};
use std::collections::HashMap;

pub struct ClusterManager {
    pub(crate) engine: StorageEngine,
    pub(crate) clusters: HashMap<String, ClusterNode>,
}

impl ClusterManager {
    pub fn new(engine: StorageEngine) -> Self {
        let mut mgr = Self {
            engine,
            clusters: HashMap::new(),
        };
        let _ = mgr.restore_all();
        mgr
    }

    pub fn create_cluster(&mut self, id: &str, cache_capacity: u64) -> Result<()> {
        if self.clusters.contains_key(id) {
            return Err(ClusterError::AlreadyExists(id.to_string()));
        }
        self.clusters
            .insert(id.to_string(), ClusterNode::new(id, cache_capacity));
        self.persist_cluster(id)?;
        Ok(())
    }

    pub fn idle_cluster(&mut self, id: &str) -> Result<()> {
        let node = self
            .clusters
            .get_mut(id)
            .ok_or_else(|| ClusterError::NotFound(id.to_string()))?;
        node.idle();
        self.persist_cluster(id)?;
        self.engine.flush()?;
        Ok(())
    }

    pub fn disable_cluster(&mut self, id: &str) -> Result<()> {
        let node = self
            .clusters
            .get_mut(id)
            .ok_or_else(|| ClusterError::NotFound(id.to_string()))?;
        node.disable();
        self.persist_cluster(id)?;
        self.engine.flush()?;
        Ok(())
    }

    pub fn enable_cluster(&mut self, id: &str) -> Result<()> {
        self.node_mut(id)?.enable();
        self.persist_cluster(id)?;
        Ok(())
    }

    pub fn cluster_status(&self, id: &str) -> Result<ClusterStatus> {
        self.clusters
            .get(id)
            .map(|n| n.status)
            .ok_or_else(|| ClusterError::NotFound(id.to_string()))
    }

    pub fn cache_entries(&self, id: &str) -> Result<u64> {
        self.clusters
            .get(id)
            .map(|n| n.cache_entries())
            .ok_or_else(|| ClusterError::NotFound(id.to_string()))
    }

    pub fn registry_mut(&mut self, id: &str) -> Result<&mut BindingRegistry> {
        Ok(&mut self.node_mut(id)?.registry)
    }

    pub fn prewarm_column(
        &mut self,
        cluster_id: &str,
        table_id: TableId,
        field_id: FieldId,
    ) -> Result<usize> {
        let data = self.engine.scan_column(cluster_id, table_id, field_id)?;
        let count = data.len();
        let node = self.node_mut(cluster_id)?;
        let cache = node.ensure_awake()?;
        cache.put_column(table_id, field_id, data);
        Ok(count)
    }

    pub fn flush(&self) -> Result<()> {
        self.engine.flush()?;
        Ok(())
    }

    pub(crate) fn node_mut(&mut self, id: &str) -> Result<&mut ClusterNode> {
        self.clusters
            .get_mut(id)
            .ok_or_else(|| ClusterError::NotFound(id.to_string()))
    }
}
