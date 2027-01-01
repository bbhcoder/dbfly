use crate::binding::{BindingError, ColumnType};
use crate::cluster::manager::ClusterManager;
use crate::cluster::types::Result;
use crate::storage::{FieldValue, RowId, TableId};
use std::collections::HashMap;

pub fn table_id_for(db_name: &str, table_name: &str) -> TableId {
    let mut hash: u32 = 2166136261;
    for b in db_name.as_bytes().iter().chain(b"/").chain(table_name.as_bytes()) {
        hash ^= *b as u32;
        hash = hash.wrapping_mul(16777619);
    }
    hash
}

pub fn infer_col_type(val: &FieldValue) -> ColumnType {
    match val {
        FieldValue::Null => ColumnType::Null,
        FieldValue::Bool(_) => ColumnType::Bool,
        FieldValue::Int(_) => ColumnType::Int,
        FieldValue::Float(_) => ColumnType::Float,
        FieldValue::Text(_) => ColumnType::Text,
        FieldValue::Bytes(_) => ColumnType::Bytes,
    }
}

impl ClusterManager {
    pub fn ensure_field_ready(
        &mut self,
        cluster_id: &str,
        db_name: &str,
        table_name: &str,
        col_name: &str,
        role: &str,
        col_type: ColumnType,
    ) -> Result<TableId> {
        if !self.clusters.contains_key(cluster_id) {
            self.create_cluster(cluster_id, 1000)?;
        }
        let tid = table_id_for(db_name, table_name);
        let reg = self.registry_mut(cluster_id)?;
        if reg.get_table(tid).is_err() {
            reg.create_table_in_db(tid, db_name, table_name);
        }
        if matches!(reg.resolve_column(tid, col_name, role), Err(BindingError::ColumnNotFound(_))) {
            reg.add_column(tid, col_name, col_type)?;
            self.persist_cluster(cluster_id)?;
        }
        Ok(tid)
    }

    pub fn add_field(&mut self, cluster_id: &str, db_name: &str, table_name: &str, row_id: RowId, role: &str, col_name: &str, value: FieldValue) -> Result<()> {
        let tid = self.ensure_field_ready(cluster_id, db_name, table_name, col_name, role, infer_col_type(&value))?;
        let mut fields = self.get_row(cluster_id, tid, row_id, role)?.unwrap_or_default();
        fields.insert(col_name.to_string(), value);
        self.put_row(cluster_id, tid, row_id, role, &fields)
    }

    pub fn up_field(&mut self, cluster_id: &str, db_name: &str, table_name: &str, row_id: RowId, role: &str, col_name: &str, value: FieldValue) -> Result<()> {
        self.add_field(cluster_id, db_name, table_name, row_id, role, col_name, value)
    }

    pub fn del_field(&mut self, cluster_id: &str, db_name: &str, table_name: &str, row_id: RowId, role: &str, col_name: &str) -> Result<bool> {
        let tid = table_id_for(db_name, table_name);
        let Some(mut fields) = self.get_row(cluster_id, tid, row_id, role)? else { return Ok(false); };
        if fields.remove(col_name).is_none() { return Ok(false); }
        if fields.is_empty() { self.delete_row(cluster_id, tid, row_id)?; } else { self.put_row(cluster_id, tid, row_id, role, &fields)?; }
        Ok(true)
    }

    pub fn get_row_named(&mut self, cluster_id: &str, db_name: &str, table_name: &str, row_id: RowId, role: &str) -> Result<Option<HashMap<String, FieldValue>>> {
        self.get_row(cluster_id, table_id_for(db_name, table_name), row_id, role)
    }

    pub fn scan_column_named(&mut self, cluster_id: &str, db_name: &str, table_name: &str, col_name: &str, role: &str) -> Result<Vec<(RowId, FieldValue)>> {
        self.scan_column(cluster_id, table_id_for(db_name, table_name), col_name, role)
    }
}
