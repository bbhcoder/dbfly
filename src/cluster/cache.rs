use crate::storage::{FieldId, FieldValue, RowData, RowId, TableId};
use moka::sync::Cache;

#[derive(Clone)]
pub struct ClusterCache {
    rows: Cache<(TableId, RowId), RowData>,
    columns: Cache<(TableId, FieldId), Vec<(RowId, FieldValue)>>,
}

impl ClusterCache {
    pub fn new(capacity: u64) -> Self {
        Self {
            rows: Cache::new(capacity),
            columns: Cache::new(capacity),
        }
    }

    pub fn get_row(&self, table_id: TableId, row_id: RowId) -> Option<RowData> {
        self.rows.get(&(table_id, row_id))
    }

    pub fn put_row(&self, table_id: TableId, row_id: RowId, data: RowData) {
        self.rows.insert((table_id, row_id), data);
    }

    pub fn invalidate_row(&self, table_id: TableId, row_id: RowId) {
        self.rows.invalidate(&(table_id, row_id));
    }

    pub fn get_column(&self, table_id: TableId, field_id: FieldId) -> Option<Vec<(RowId, FieldValue)>> {
        self.columns.get(&(table_id, field_id))
    }

    pub fn put_column(&self, table_id: TableId, field_id: FieldId, data: Vec<(RowId, FieldValue)>) {
        self.columns.insert((table_id, field_id), data);
    }

    pub fn invalidate_column(&self, table_id: TableId, field_id: FieldId) {
        self.columns.invalidate(&(table_id, field_id));
    }

    pub fn clear(&self) {
        self.rows.invalidate_all();
        self.columns.invalidate_all();
        self.rows.run_pending_tasks();
        self.columns.run_pending_tasks();
    }

    pub fn total_entries(&self) -> u64 {
        self.rows.run_pending_tasks();
        self.columns.run_pending_tasks();
        self.rows.entry_count() + self.columns.entry_count()
    }
}
