use crate::storage::engine::StorageEngine;
use crate::storage::keys::{encode_col_key, encode_row_key};
use crate::storage::types::{Result, RowData, RowId, TableId};

pub enum StorageBatchOp {
    Put { table_id: TableId, row_id: RowId, fields: RowData },
    Delete { table_id: TableId, row_id: RowId },
}

impl StorageEngine {
    pub fn write_batch(&self, cluster_id: &str, ops: &[StorageBatchOp]) -> Result<usize> {
        let part = self.cluster_partition(cluster_id)?;
        let mut batch = self.keyspace.batch();
        for op in ops {
            match op {
                StorageBatchOp::Put { table_id, row_id, fields } => {
                    let row_key = encode_row_key(*table_id, *row_id);
                    if let Some(old_bytes) = part.get(&row_key)? {
                        let old_fields: RowData = bincode::deserialize(&old_bytes)?;
                        for &old_fid in old_fields.keys() {
                            if !fields.contains_key(&old_fid) {
                                batch.remove(&part, encode_col_key(*table_id, old_fid, *row_id));
                            }
                        }
                    }
                    batch.insert(&part, row_key, bincode::serialize(fields)?);
                    for (&fid, val) in fields {
                        batch.insert(&part, encode_col_key(*table_id, fid, *row_id), bincode::serialize(val)?);
                    }
                }
                StorageBatchOp::Delete { table_id, row_id } => {
                    let row_key = encode_row_key(*table_id, *row_id);
                    if let Some(old_bytes) = part.get(&row_key)? {
                        let old_fields: RowData = bincode::deserialize(&old_bytes)?;
                        for &old_fid in old_fields.keys() {
                            batch.remove(&part, encode_col_key(*table_id, old_fid, *row_id));
                        }
                        batch.remove(&part, row_key);
                    }
                }
            }
        }
        batch.commit()?;
        Ok(ops.len())
    }
}
