use crate::binding::registry::BindingRegistry;
use crate::storage::{FieldId, TableId};
use std::collections::HashSet;

impl BindingRegistry {
    pub fn mark_indexed(&mut self, table_id: TableId, field_id: FieldId) {
        self.indexed_fields.entry(table_id).or_default().insert(field_id);
    }

    pub fn is_indexed(&self, table_id: TableId, field_id: FieldId) -> bool {
        self.indexed_fields
            .get(&table_id)
            .map_or(false, |s| s.contains(&field_id))
    }

    pub fn indexed_fields_for(&self, table_id: TableId) -> HashSet<FieldId> {
        self.indexed_fields.get(&table_id).cloned().unwrap_or_default()
    }
}
