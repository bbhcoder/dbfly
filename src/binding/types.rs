use crate::storage::{FieldId, TableId};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ColumnType {
    Null,
    Bool,
    Int,
    Float,
    Text,
    Bytes,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColumnDef {
    pub field_id: FieldId,
    pub logical_name: String,
    pub dynamic_alias: Option<String>,
    pub col_type: ColumnType,
    pub allowed_roles: HashSet<String>,
}

impl ColumnDef {
    pub fn active_name(&self) -> &str {
        self.dynamic_alias.as_deref().unwrap_or(&self.logical_name)
    }

    pub fn is_role_allowed(&self, role: &str) -> bool {
        self.allowed_roles.is_empty() || self.allowed_roles.contains(role)
    }
}

fn default_db() -> String {
    "default".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableBinding {
    pub table_id: TableId,
    #[serde(default = "default_db")]
    pub db_name: String,
    pub table_name: String,
    pub schema_version: u64,
    pub next_field_id: FieldId,
    pub columns: HashMap<FieldId, ColumnDef>,
}

#[derive(Debug, Error, PartialEq)]
pub enum BindingError {
    #[error("table not found: {0}")]
    TableNotFound(TableId),
    #[error("column not found: {0}")]
    ColumnNotFound(String),
    #[error("access denied for column: {0}")]
    AccessDenied(String),
    #[error("type conversion failed")]
    TypeConversionFailed,
}

pub type Result<T> = std::result::Result<T, BindingError>;
