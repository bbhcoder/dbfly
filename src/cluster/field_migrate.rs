use crate::binding::coerce::coerce_value;
use crate::binding::ColumnType;
use crate::cluster::field_ops::table_id_for;
use crate::cluster::manager::ClusterManager;
use crate::cluster::types::Result;

impl ClusterManager {
    pub fn migrate_field(
        &mut self,
        cluster_id: &str,
        db_name: &str,
        table_name: &str,
        role: &str,
        from_col: &str,
        to_col: &str,
        target_type: ColumnType,
    ) -> Result<usize> {
        let tid = table_id_for(db_name, table_name);
        let entries = self.scan_column(cluster_id, tid, from_col, role)?;
        self.ensure_field_ready(cluster_id, db_name, table_name, to_col, role, target_type.clone())?;

        let mut migrated = 0;
        for (row_id, val) in entries {
            let new_val = coerce_value(&val, &target_type)?;
            let mut fields = self.get_row(cluster_id, tid, row_id, role)?.unwrap_or_default();
            if from_col != to_col {
                fields.remove(from_col);
            }
            fields.insert(to_col.to_string(), new_val);
            self.put_row(cluster_id, tid, row_id, role, &fields)?;
            migrated += 1;
        }
        Ok(migrated)
    }
}
