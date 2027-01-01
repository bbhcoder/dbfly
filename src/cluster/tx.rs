use crate::binding::encode_row;
use crate::cluster::field_ops::{infer_col_type, table_id_for};
use crate::cluster::manager::ClusterManager;
use crate::cluster::types::Result;
use crate::storage::{FieldValue, RowData, RowId, StorageBatchOp, TableId};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum TxOp {
    Put { db: String, tb: String, row: RowId, fields: HashMap<String, FieldValue> },
    Delete { db: String, tb: String, row: RowId },
}

enum PreparedOp {
    Put { tid: TableId, rid: RowId, encoded: RowData, old: Option<RowData> },
    Delete { tid: TableId, rid: RowId, old: Option<RowData> },
}

impl ClusterManager {
    pub fn exec_tx(&mut self, cluster_id: &str, role: &str, ops: &[TxOp]) -> Result<usize> {
        let mut prepared = Vec::with_capacity(ops.len());
        for op in ops {
            match op {
                TxOp::Put { db, tb, row, fields } => {
                    let tid = table_id_for(db, tb);
                    for (k, v) in fields {
                        self.ensure_field_ready(cluster_id, db, tb, k, role, infer_col_type(v))?;
                    }
                    let old = self.engine.get_row(cluster_id, tid, *row)?;
                    let node = self.node_mut(cluster_id)?;
                    node.ensure_awake()?;
                    let encoded = encode_row(&node.registry, tid, role, fields)?;
                    prepared.push(PreparedOp::Put { tid, rid: *row, encoded, old });
                }
                TxOp::Delete { db, tb, row } => {
                    let tid = table_id_for(db, tb);
                    let old = self.engine.get_row(cluster_id, tid, *row)?;
                    self.node_mut(cluster_id)?.ensure_awake()?;
                    prepared.push(PreparedOp::Delete { tid, rid: *row, old });
                }
            }
        }

        let batch_ops: Vec<StorageBatchOp> = prepared
            .iter()
            .map(|p| match p {
                PreparedOp::Put { tid, rid, encoded, .. } => {
                    StorageBatchOp::Put { table_id: *tid, row_id: *rid, fields: encoded.clone() }
                }
                PreparedOp::Delete { tid, rid, .. } => {
                    StorageBatchOp::Delete { table_id: *tid, row_id: *rid }
                }
            })
            .collect();

        let committed = self.engine.write_batch(cluster_id, &batch_ops)?;

        let cache = self.node_mut(cluster_id)?.ensure_awake()?.clone();
        for p in &prepared {
            match p {
                PreparedOp::Put { tid, rid, encoded, old } => {
                    if let Some(prev) = old {
                        for &fid in prev.keys() { cache.invalidate_column(*tid, fid); }
                    }
                    for &fid in encoded.keys() { cache.invalidate_column(*tid, fid); }
                    cache.put_row(*tid, *rid, encoded.clone());
                    self.sync_index_put(cluster_id, *tid, *rid, old.as_ref(), encoded)?;
                }
                PreparedOp::Delete { tid, rid, old } => {
                    cache.invalidate_row(*tid, *rid);
                    if let Some(prev) = old {
                        for &fid in prev.keys() { cache.invalidate_column(*tid, fid); }
                    }
                    self.sync_index_delete(cluster_id, *tid, *rid, old.as_ref())?;
                }
            }
        }
        Ok(committed)
    }
}
