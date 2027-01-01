use crate::binding::coerce::coerce_value;
use crate::binding::types::{BindingError, ColumnType, Result, TableBinding};
use crate::storage::{FieldId, FieldValue, RowId};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SchemaChange {
    ChangeColumnType { field_id: FieldId, new_type: ColumnType },
    RotateAlias { field_id: FieldId, new_alias: Option<String> },
    RestrictRoles { field_id: FieldId, roles: HashSet<String> },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PreDeployReport {
    pub current_version: u64,
    pub next_version: u64,
    pub safe: bool,
    pub scanned_rows: usize,
    pub failing_row_ids: Vec<RowId>,
    pub warnings: Vec<String>,
}

impl SchemaChange {
    pub fn field_id(&self) -> FieldId {
        match self {
            SchemaChange::ChangeColumnType { field_id, .. } => *field_id,
            SchemaChange::RotateAlias { field_id, .. } => *field_id,
            SchemaChange::RestrictRoles { field_id, .. } => *field_id,
        }
    }
}

pub fn evaluate_change(
    table: &TableBinding,
    change: &SchemaChange,
    column_data: &[(RowId, FieldValue)],
) -> Result<PreDeployReport> {
    let field_id = change.field_id();
    let col = table
        .columns
        .get(&field_id)
        .ok_or_else(|| BindingError::ColumnNotFound(field_id.to_string()))?;

    let mut failing_row_ids = Vec::new();
    let mut warnings = Vec::new();

    match change {
        SchemaChange::ChangeColumnType { new_type, .. } => {
            for (row_id, val) in column_data {
                if coerce_value(val, new_type).is_err() {
                    failing_row_ids.push(*row_id);
                }
            }
        }
        SchemaChange::RotateAlias { new_alias, .. } => {
            warnings.push(format!(
                "clients using '{}' will break after alias rotation to '{:?}'",
                col.active_name(),
                new_alias
            ));
        }
        SchemaChange::RestrictRoles { roles, .. } => {
            warnings.push(format!(
                "column '{}' restricted to {} role(s)",
                col.active_name(),
                roles.len()
            ));
        }
    }

    Ok(PreDeployReport {
        current_version: table.schema_version,
        next_version: table.schema_version + 1,
        safe: failing_row_ids.is_empty(),
        scanned_rows: column_data.len(),
        failing_row_ids,
        warnings,
    })
}
