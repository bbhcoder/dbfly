use crate::binding::types::{BindingError, ColumnType, Result};
use crate::storage::FieldValue;

pub fn coerce_value(val: &FieldValue, target: &ColumnType) -> Result<FieldValue> {
    match (val, target) {
        (FieldValue::Null, _) | (_, ColumnType::Null) => Ok(FieldValue::Null),
        (FieldValue::Bool(b), ColumnType::Bool) => Ok(FieldValue::Bool(*b)),
        (FieldValue::Int(i), ColumnType::Int) => Ok(FieldValue::Int(*i)),
        (FieldValue::Float(f), ColumnType::Float) => Ok(FieldValue::Float(*f)),
        (FieldValue::Text(s), ColumnType::Text) => Ok(FieldValue::Text(s.clone())),
        (FieldValue::Bytes(b), ColumnType::Bytes) => Ok(FieldValue::Bytes(b.clone())),
        (FieldValue::Int(i), ColumnType::Float) => Ok(FieldValue::Float(*i as f64)),
        (FieldValue::Int(i), ColumnType::Text) => Ok(FieldValue::Text(i.to_string())),
        (FieldValue::Float(f), ColumnType::Text) => Ok(FieldValue::Text(f.to_string())),
        (FieldValue::Bool(b), ColumnType::Text) => Ok(FieldValue::Text(b.to_string())),
        (FieldValue::Text(s), ColumnType::Int) => s
            .parse::<i64>()
            .map(FieldValue::Int)
            .map_err(|_| BindingError::TypeConversionFailed),
        (FieldValue::Text(s), ColumnType::Float) => s
            .parse::<f64>()
            .map(FieldValue::Float)
            .map_err(|_| BindingError::TypeConversionFailed),
        (FieldValue::Text(s), ColumnType::Bool) => s
            .parse::<bool>()
            .map(FieldValue::Bool)
            .map_err(|_| BindingError::TypeConversionFailed),
        _ => Err(BindingError::TypeConversionFailed),
    }
}
