use crate::binding::{decode_column, decode_row, encode_row};
use crate::cluster::manager::ClusterManager;
use crate::cluster::types::Result;
use crate::storage::{FieldValue, RowId, TableId};
use std::collections::HashMap;

impl ClusterManager {
    pub fn put_row(
        &mut self,
        cluster_id: &str,
        table_id: TableId,
        row_id: RowId,
        role: &str,
        input: &HashMap<String, FieldValue>,
    ) -> Result<()> {
        let old_row = self.engine.get_row(cluster_id, table_id, row_id)?;
        let raw = {
            let node = self.node_mut(cluster_id)?;
            let cache = node.ensure_awake()?.clone();
            let encoded = encode_row(&node.registry, table_id, role, input)?;
            if let Some(ref prev) = old_row {
                for &fid in prev.keys() { cache.invalidate_column(table_id, fid); }
            }
            for &field_id in encoded.keys() { cache.invalidate_column(table_id, field_id); }
            cache.put_row(table_id, row_id, encoded.clone());
            encoded
        };
        self.engine.put_row(cluster_id, table_id, row_id, &raw)?;
        self.sync_index_put(cluster_id, table_id, row_id, old_row.as_ref(), &raw)?;
        Ok(())
    }

    pub fn delete_row(&mut self, cluster_id: &str, table_id: TableId, row_id: RowId) -> Result<bool> {
        let old_row = self.engine.get_row(cluster_id, table_id, row_id)?;
        {
            let node = self.node_mut(cluster_id)?;
            let cache = node.ensure_awake()?.clone();
            cache.invalidate_row(table_id, row_id);
            if let Some(ref prev) = old_row {
                for &fid in prev.keys() { cache.invalidate_column(table_id, fid); }
            }
        }
        let deleted = self.engine.delete_row(cluster_id, table_id, row_id)?;
        self.sync_index_delete(cluster_id, table_id, row_id, old_row.as_ref())?;
        Ok(deleted)
    }

    pub fn get_row(
        &mut self,
        cluster_id: &str,
        table_id: TableId,
        row_id: RowId,
        role: &str,
    ) -> Result<Option<HashMap<String, FieldValue>>> {
        let cached = {
            let node = self.node_mut(cluster_id)?;
            node.ensure_awake()?.get_row(table_id, row_id)
        };
        let raw = match cached {
            Some(data) => Some(data),
            None => {
                let from_disk = self.engine.get_row(cluster_id, table_id, row_id)?;
                if let Some(ref data) = from_disk {
                    self.node_mut(cluster_id)?.ensure_awake()?.put_row(table_id, row_id, data.clone());
                }
                from_disk
            }
        };
        match raw {
            Some(data) => Ok(Some(decode_row(&self.node_mut(cluster_id)?.registry, table_id, role, &data)?)),
            None => Ok(None),
        }
    }

    pub fn scan_column(
        &mut self,
        cluster_id: &str,
        table_id: TableId,
        col_name: &str,
        role: &str,
    ) -> Result<Vec<(RowId, FieldValue)>> {
        let (field_id, cached) = {
            let node = self.node_mut(cluster_id)?;
            let cache = node.ensure_awake()?.clone();
            let col = node.registry.resolve_column(table_id, col_name, role)?;
            (col.field_id, cache.get_column(table_id, col.field_id))
        };
        let raw = match cached {
            Some(data) => data,
            None => {
                let from_disk = self.engine.scan_column(cluster_id, table_id, field_id)?;
                self.node_mut(cluster_id)?.ensure_awake()?.put_column(table_id, field_id, from_disk.clone());
                from_disk
            }
        };
        Ok(decode_column(&self.node_mut(cluster_id)?.registry, table_id, col_name, role, &raw)?)
    }
}
