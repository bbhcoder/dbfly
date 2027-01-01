use crate::cluster::field_ops::table_id_for;
use crate::cluster::manager::ClusterManager;
use crate::cluster::types::{ClusterError, Result};
use crate::storage::RowId;
use serde::Serialize;
use std::collections::HashSet;

#[derive(Debug, Clone, Serialize)]
pub struct TableReport {
    pub db_name: String,
    pub table_name: String,
    pub schema_version: u64,
    pub column_count: usize,
    pub columns: Vec<String>,
    pub row_count: usize,
    pub row_ids: Vec<RowId>,
    pub bytes: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClusterReport {
    pub cluster_id: String,
    pub status: String,
    pub db_count: usize,
    pub dbs: Vec<String>,
    pub table_count: usize,
    pub total_columns: usize,
    pub total_rows: usize,
    pub total_bytes: usize,
    pub tables: Vec<TableReport>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GlobalReport {
    pub cluster_count: usize,
    pub total_bytes: usize,
    pub total_rows: usize,
    pub clusters: Vec<ClusterReport>,
}

impl ClusterManager {
    pub fn cluster_report(&self, cluster_id: &str) -> Result<ClusterReport> {
        let node = self
            .clusters
            .get(cluster_id)
            .ok_or_else(|| ClusterError::NotFound(cluster_id.to_string()))?;
        let st = self.engine.cluster_stats(cluster_id)?;
        let mut dbs = HashSet::new();
        let mut tables = Vec::new();
        let mut total_columns = 0;

        for tb in node.registry.tables().values() {
            dbs.insert(tb.db_name.clone());
            let mut cols: Vec<String> = tb.columns.values().map(|c| c.active_name().to_string()).collect();
            cols.sort();
            total_columns += cols.len();
            let tst = st.tables.get(&tb.table_id).cloned().unwrap_or_default();
            tables.push(TableReport {
                db_name: tb.db_name.clone(),
                table_name: tb.table_name.clone(),
                schema_version: tb.schema_version,
                column_count: cols.len(),
                columns: cols,
                row_count: tst.row_count,
                row_ids: tst.row_ids,
                bytes: tst.bytes,
            });
        }
        let mut db_list: Vec<String> = dbs.into_iter().collect();
        db_list.sort();
        Ok(ClusterReport {
            cluster_id: node.id.clone(),
            status: format!("{:?}", node.status),
            db_count: db_list.len(),
            dbs: db_list,
            table_count: tables.len(),
            total_columns,
            total_rows: st.total_rows,
            total_bytes: st.total_bytes,
            tables,
        })
    }

    pub fn table_report(&self, cluster_id: &str, db_name: &str, table_name: &str) -> Result<TableReport> {
        let rep = self.cluster_report(cluster_id)?;
        let tid = table_id_for(db_name, table_name);
        let node = self.clusters.get(cluster_id).ok_or_else(|| ClusterError::NotFound(cluster_id.into()))?;
        let tb = node.registry.get_table(tid)?;
        rep.tables
            .into_iter()
            .find(|t| t.table_name == tb.table_name && t.db_name == tb.db_name)
            .ok_or_else(|| ClusterError::NotFound(format!("{db_name}/{table_name}")))
    }

    pub fn global_report(&self) -> Result<GlobalReport> {
        let mut clusters = Vec::new();
        let mut total_bytes = 0;
        let mut total_rows = 0;
        let mut ids: Vec<&String> = self.clusters.keys().collect();
        ids.sort();
        for id in ids {
            let rep = self.cluster_report(id)?;
            total_bytes += rep.total_bytes;
            total_rows += rep.total_rows;
            clusters.push(rep);
        }
        Ok(GlobalReport {
            cluster_count: clusters.len(),
            total_bytes,
            total_rows,
            clusters,
        })
    }
}
