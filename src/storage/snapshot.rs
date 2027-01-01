use crate::storage::engine::StorageEngine;
use crate::storage::keys::{
    decode_col_row_id, decode_row_id, encode_col_prefix, encode_row_key, encode_row_prefix,
};
use crate::storage::types::{FieldId, FieldValue, Result, RowData, RowId, TableId};
use fjall::Snapshot;

pub struct StorageSnapshot {
    pub(crate) inner: Snapshot,
}

impl StorageEngine {
    pub fn snapshot(&self, cluster_id: &str) -> Result<StorageSnapshot> {
        let part = self.cluster_partition(cluster_id)?;
        Ok(StorageSnapshot { inner: part.snapshot() })
    }
}

impl StorageSnapshot {
    pub fn get_row(&self, table_id: TableId, row_id: RowId) -> Result<Option<RowData>> {
        match self.inner.get(encode_row_key(table_id, row_id)).map_err(fjall::Error::from)? {
            Some(bytes) => Ok(Some(bincode::deserialize(&bytes)?)),
            None => Ok(None),
        }
    }

    pub fn scan_column(&self, table_id: TableId, field_id: FieldId) -> Result<Vec<(RowId, FieldValue)>> {
        let mut results = Vec::new();
        for item in self.inner.prefix(encode_col_prefix(table_id, field_id)) {
            let (k, v) = item.map_err(fjall::Error::from)?;
            results.push((decode_col_row_id(&k)?, bincode::deserialize(&v)?));
        }
        Ok(results)
    }

    pub fn list_table_row_ids(&self, table_id: TableId) -> Result<Vec<RowId>> {
        let mut ids = Vec::new();
        for item in self.inner.prefix(encode_row_prefix(table_id)) {
            let (k, _) = item.map_err(fjall::Error::from)?;
            ids.push(decode_row_id(&k)?);
        }
        Ok(ids)
    }
}
