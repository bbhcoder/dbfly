use crate::binding::{evaluate_change, PreDeployReport, SchemaChange};
use crate::cluster::manager::ClusterManager;
use crate::cluster::types::Result;
use crate::storage::TableId;

impl ClusterManager {
    pub fn pre_deploy_check(
        &mut self,
        cluster_id: &str,
        table_id: TableId,
        change: &SchemaChange,
    ) -> Result<PreDeployReport> {
        let field_id = change.field_id();
        let raw_col = self.engine.scan_column(cluster_id, table_id, field_id)?;
        let node = self.node_mut(cluster_id)?;
        let _ = node.ensure_awake()?;
        let table = node.registry.get_table(table_id)?;
        Ok(evaluate_change(table, change, &raw_col)?)
    }
}
