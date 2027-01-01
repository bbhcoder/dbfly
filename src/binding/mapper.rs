use crate::binding::coerce::coerce_value;
use crate::binding::registry::BindingRegistry;
use crate::binding::types::Result;
use crate::storage::{FieldValue, RowData, RowId, TableId};
use std::collections::HashMap;

pub fn encode_row(
    registry: &BindingRegistry,
    table_id: TableId,
    role: &str,
    input: &HashMap<String, FieldValue>,
) -> Result<RowData> {
    let mut row = RowData::new();
    for (name, val) in input {
        let col = registry.resolve_column(table_id, name, role)?;
        let coerced = coerce_value(val, &col.col_type)?;
        row.insert(col.field_id, coerced);
    }
    Ok(row)
}

pub fn decode_row(
    registry: &BindingRegistry,
    table_id: TableId,
    role: &str,
    raw: &RowData,
) -> Result<HashMap<String, FieldValue>> {
    let table = registry.get_table(table_id)?;
    let mut out = HashMap::new();
    for (&field_id, val) in raw {
        if let Some(col) = table.columns.get(&field_id) {
            if col.is_role_allowed(role) {
                let coerced = coerce_value(val, &col.col_type)?;
                out.insert(col.active_name().to_string(), coerced);
            }
        }
    }
    Ok(out)
}

pub fn decode_column(
    registry: &BindingRegistry,
    table_id: TableId,
    col_name: &str,
    role: &str,
    raw: &[(RowId, FieldValue)],
) -> Result<Vec<(RowId, FieldValue)>> {
    let col = registry.resolve_column(table_id, col_name, role)?;
    let mut out = Vec::with_capacity(raw.len());
    for (row_id, val) in raw {
        out.push((*row_id, coerce_value(val, &col.col_type)?));
    }
    Ok(out)
}
