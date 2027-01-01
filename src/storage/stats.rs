use crate::storage::engine::StorageEngine;
use crate::storage::types::{Result, RowId, TableId};
use fjall::PartitionCreateOptions;
use serde::Serialize;
use std::collections::HashMap;

#[derive(Debug, Default, Clone, Serialize)]
pub struct TableStorageStats {
    pub row_count: usize,
    pub row_ids: Vec<RowId>,
    pub bytes: usize,
}

#[derive(Debug, Default, Clone, Serialize)]
pub struct ClusterStorageStats {
    pub total_bytes: usize,
    pub total_rows: usize,
    pub tables: HashMap<TableId, TableStorageStats>,
}

impl StorageEngine {
    pub fn cluster_stats(&self, cluster_id: &str) -> Result<ClusterStorageStats> {
        let part = self
            .keyspace
            .open_partition(cluster_id, PartitionCreateOptions::default())?;
        let mut stats = ClusterStorageStats::default();
        for item in part.iter() {
            let (k, v) = item?;
            let size = k.len() + v.len();
            stats.total_bytes += size;
            if k.len() >= 5 {
                let tid = u32::from_be_bytes([k[1], k[2], k[3], k[4]]);
                let entry = stats.tables.entry(tid).or_default();
                entry.bytes += size;
                if k[0] == b'R' && k.len() == 13 {
                    let rid = u64::from_be_bytes([
                        k[5], k[6], k[7], k[8], k[9], k[10], k[11], k[12],
                    ]);
                    entry.row_count += 1;
                    entry.row_ids.push(rid);
                    stats.total_rows += 1;
                }
            }
        }
        for t in stats.tables.values_mut() {
            t.row_ids.sort_unstable();
        }
        Ok(stats)
    }
}
