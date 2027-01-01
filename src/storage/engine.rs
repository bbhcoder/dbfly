use crate::storage::keys::{decode_col_row_id, encode_col_key, encode_col_prefix, encode_row_key};
use crate::storage::types::{FieldId, FieldValue, Result, RowData, RowId, TableId};
use fjall::{Config, Keyspace, PartitionCreateOptions, PartitionHandle, PersistMode};
use std::path::Path;

pub struct StorageEngine {
    pub(crate) keyspace: Keyspace,
}

impl StorageEngine {
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self> {
        let keyspace = Config::new(path).open()?;
        Ok(Self { keyspace })
    }

    pub(crate) fn cluster_partition(&self, cluster_id: &str) -> Result<PartitionHandle> {
        Ok(self.keyspace.open_partition(cluster_id, PartitionCreateOptions::default())?)
    }

    pub fn put_row(&self, cluster_id: &str, table_id: TableId, row_id: RowId, fields: &RowData) -> Result<()> {
        let part = self.cluster_partition(cluster_id)?;
        let row_key = encode_row_key(table_id, row_id);
        if let Some(old_bytes) = part.get(&row_key)? {
            let old_fields: RowData = bincode::deserialize(&old_bytes)?;
            for &old_fid in old_fields.keys() {
                if !fields.contains_key(&old_fid) {
                    part.remove(encode_col_key(table_id, old_fid, row_id))?;
                }
            }
        }
        part.insert(row_key, bincode::serialize(fields)?)?;
        for (&field_id, value) in fields {
            part.insert(encode_col_key(table_id, field_id, row_id), bincode::serialize(value)?)?;
        }
        Ok(())
    }

    pub fn delete_row(&self, cluster_id: &str, table_id: TableId, row_id: RowId) -> Result<bool> {
        let part = self.cluster_partition(cluster_id)?;
        let row_key = encode_row_key(table_id, row_id);
        let Some(old_bytes) = part.get(&row_key)? else { return Ok(false); };
        let old_fields: RowData = bincode::deserialize(&old_bytes)?;
        for &old_fid in old_fields.keys() {
            part.remove(encode_col_key(table_id, old_fid, row_id))?;
        }
        part.remove(row_key)?;
        Ok(true)
    }

    pub fn get_row(&self, cluster_id: &str, table_id: TableId, row_id: RowId) -> Result<Option<RowData>> {
        let part = self.cluster_partition(cluster_id)?;
        match part.get(encode_row_key(table_id, row_id))? {
            Some(bytes) => Ok(Some(bincode::deserialize(&bytes)?)),
            None => Ok(None),
        }
    }

    pub fn scan_column(&self, cluster_id: &str, table_id: TableId, field_id: FieldId) -> Result<Vec<(RowId, FieldValue)>> {
        let part = self.cluster_partition(cluster_id)?;
        let mut results = Vec::new();
        for item in part.prefix(encode_col_prefix(table_id, field_id)) {
            let (k, v) = item?;
            results.push((decode_col_row_id(&k)?, bincode::deserialize(&v)?));
        }
        Ok(results)
    }

    pub fn flush(&self) -> Result<()> {
        self.keyspace.persist(PersistMode::SyncAll)?;
        Ok(())
    }
}
