use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

pub type TableId = u32;
pub type FieldId = u32;
pub type RowId = u64;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum FieldValue {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
    Bytes(Vec<u8>),
}

pub type RowData = BTreeMap<FieldId, FieldValue>;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("engine error: {0}")]
    Engine(#[from] fjall::Error),
    #[error("codec error: {0}")]
    Codec(#[from] bincode::Error),
    #[error("invalid key format")]
    InvalidKey,
}

pub type Result<T> = std::result::Result<T, StorageError>;
