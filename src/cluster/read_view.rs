use crate::binding::{decode_column, decode_row, BindingRegistry};
use crate::cluster::manager::ClusterManager;
use crate::cluster::query::types::FilterOp;
use crate::cluster::types::Result;
use crate::storage::{FieldValue, RowId, StorageSnapshot, TableId};
use std::collections::HashMap;

pub struct ClusterReadView {
    snapshot: StorageSnapshot,
    registry: BindingRegistry,
}

impl ClusterManager {
    pub fn read_view(&mut self, cluster_id: &str) -> Result<ClusterReadView> {
        let registry = {
            let node = self.node_mut(cluster_id)?;
            node.ensure_awake()?;
            node.registry.clone()
        };
        let snapshot = self.engine.snapshot(cluster_id)?;
        Ok(ClusterReadView { snapshot, registry })
    }
}

impl ClusterReadView {
    pub fn get_row(&self, table_id: TableId, row_id: RowId, role: &str) -> Result<Option<HashMap<String, FieldValue>>> {
        match self.snapshot.get_row(table_id, row_id)? {
            Some(raw) => Ok(Some(decode_row(&self.registry, table_id, role, &raw)?)),
            None => Ok(None),
        }
    }

    pub fn scan_column(&self, table_id: TableId, col_name: &str, role: &str) -> Result<Vec<(RowId, FieldValue)>> {
        let col = self.registry.resolve_column(table_id, col_name, role)?;
        let raw = self.snapshot.scan_column(table_id, col.field_id)?;
        Ok(decode_column(&self.registry, table_id, col_name, role, &raw)?)
    }

    pub fn list_table_row_ids(&self, table_id: TableId) -> Result<Vec<RowId>> {
        Ok(self.snapshot.list_table_row_ids(table_id)?)
    }

    pub(crate) fn try_index_filter(
        &self,
        table_id: TableId,
        col_name: &str,
        role: &str,
        op: &FilterOp,
        val: &FieldValue,
    ) -> Result<Option<Vec<RowId>>> {
        let col = self.registry.resolve_column(table_id, col_name, role)?;
        if !self.registry.is_indexed(table_id, col.field_id) {
            return Ok(None);
        }
        let ids = match op {
            FilterOp::Eq => self.snapshot.index_eq(table_id, col.field_id, val)?,
            FilterOp::Gt => self.snapshot.index_range(table_id, col.field_id, val, true, false)?,
            FilterOp::Gte => self.snapshot.index_range(table_id, col.field_id, val, true, true)?,
            FilterOp::Lt => self.snapshot.index_range(table_id, col.field_id, val, false, false)?,
            FilterOp::Lte => self.snapshot.index_range(table_id, col.field_id, val, false, true)?,
            _ => return Ok(None),
        };
        Ok(Some(ids))
    }
}
