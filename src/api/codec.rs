use crate::api::pb::{value::Kind, Value};
use crate::binding::ColumnType;
use crate::cluster::ClusterError;
use crate::storage::FieldValue;
use tonic::Status;

pub fn to_status(err: ClusterError) -> Status {
    match err {
        ClusterError::NotFound(m) => Status::not_found(m),
        ClusterError::AlreadyExists(m) => Status::already_exists(m),
        ClusterError::Disabled(m) => Status::failed_precondition(m),
        ClusterError::Binding(e) => Status::invalid_argument(e.to_string()),
        ClusterError::Storage(e) => Status::internal(e.to_string()),
    }
}

pub fn parse_col_type(s: &str) -> Result<ColumnType, Status> {
    match s.to_lowercase().as_str() {
        "null" => Ok(ColumnType::Null),
        "bool" => Ok(ColumnType::Bool),
        "int" => Ok(ColumnType::Int),
        "float" => Ok(ColumnType::Float),
        "text" => Ok(ColumnType::Text),
        "bytes" => Ok(ColumnType::Bytes),
        _ => Err(Status::invalid_argument(format!("unknown type: {s}"))),
    }
}

pub fn from_proto_val(v: Value) -> FieldValue {
    match v.kind {
        Some(Kind::BoolVal(b)) => FieldValue::Bool(b),
        Some(Kind::IntVal(i)) => FieldValue::Int(i),
        Some(Kind::FloatVal(f)) => FieldValue::Float(f),
        Some(Kind::TextVal(t)) => FieldValue::Text(t),
        Some(Kind::BytesVal(b)) => FieldValue::Bytes(b),
        _ => FieldValue::Null,
    }
}

pub fn to_proto_val(v: FieldValue) -> Value {
    let kind = match v {
        FieldValue::Null => Kind::NullVal(true),
        FieldValue::Bool(b) => Kind::BoolVal(b),
        FieldValue::Int(i) => Kind::IntVal(i),
        FieldValue::Float(f) => Kind::FloatVal(f),
        FieldValue::Text(t) => Kind::TextVal(t),
        FieldValue::Bytes(b) => Kind::BytesVal(b),
    };
    Value { kind: Some(kind) }
}
