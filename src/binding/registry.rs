use crate::binding::types::{BindingError, ColumnDef, ColumnType, Result, TableBinding};
use crate::storage::{FieldId, TableId};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct BindingRegistry {
    tables: HashMap<TableId, TableBinding>,
    #[serde(default)]
    pub(crate) indexed_fields: HashMap<TableId, HashSet<FieldId>>,
}

impl BindingRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn create_table(&mut self, table_id: TableId, table_name: &str) {
        self.create_table_in_db(table_id, "default", table_name);
    }

    pub fn create_table_in_db(&mut self, table_id: TableId, db_name: &str, table_name: &str) {
        self.tables.insert(
            table_id,
            TableBinding {
                table_id,
                db_name: db_name.to_string(),
                table_name: table_name.to_string(),
                schema_version: 1,
                next_field_id: 1,
                columns: HashMap::new(),
            },
        );
    }

    pub fn tables(&self) -> &HashMap<TableId, TableBinding> {
        &self.tables
    }

    pub fn add_column(&mut self, table_id: TableId, name: &str, col_type: ColumnType) -> Result<FieldId> {
        let table = self.table_mut(table_id)?;
        let field_id = table.next_field_id;
        table.next_field_id += 1;
        table.schema_version += 1;
        table.columns.insert(
            field_id,
            ColumnDef {
                field_id,
                logical_name: name.to_string(),
                dynamic_alias: None,
                col_type,
                allowed_roles: HashSet::new(),
            },
        );
        Ok(field_id)
    }

    pub fn change_column_type(&mut self, table_id: TableId, field_id: FieldId, new_type: ColumnType) -> Result<()> {
        let table = self.table_mut(table_id)?;
        let col = table.columns.get_mut(&field_id).ok_or_else(|| BindingError::ColumnNotFound(field_id.to_string()))?;
        col.col_type = new_type;
        table.schema_version += 1;
        Ok(())
    }

    pub fn rotate_alias(&mut self, table_id: TableId, field_id: FieldId, alias: Option<String>) -> Result<()> {
        let table = self.table_mut(table_id)?;
        let col = table.columns.get_mut(&field_id).ok_or_else(|| BindingError::ColumnNotFound(field_id.to_string()))?;
        col.dynamic_alias = alias;
        table.schema_version += 1;
        Ok(())
    }

    pub fn set_roles(&mut self, table_id: TableId, field_id: FieldId, roles: HashSet<String>) -> Result<()> {
        let table = self.table_mut(table_id)?;
        let col = table.columns.get_mut(&field_id).ok_or_else(|| BindingError::ColumnNotFound(field_id.to_string()))?;
        col.allowed_roles = roles;
        table.schema_version += 1;
        Ok(())
    }

    pub fn get_table(&self, table_id: TableId) -> Result<&TableBinding> {
        self.tables.get(&table_id).ok_or(BindingError::TableNotFound(table_id))
    }

    pub fn resolve_column(&self, table_id: TableId, name: &str, role: &str) -> Result<&ColumnDef> {
        let table = self.get_table(table_id)?;
        let col = table.columns.values().find(|c| c.active_name() == name)
            .ok_or_else(|| BindingError::ColumnNotFound(name.to_string()))?;
        if !col.is_role_allowed(role) {
            return Err(BindingError::AccessDenied(name.to_string()));
        }
        Ok(col)
    }

    fn table_mut(&mut self, table_id: TableId) -> Result<&mut TableBinding> {
        self.tables.get_mut(&table_id).ok_or(BindingError::TableNotFound(table_id))
    }
}
