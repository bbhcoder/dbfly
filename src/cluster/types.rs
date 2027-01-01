use crate::binding::BindingError;
use crate::storage::StorageError;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClusterStatus {
    Active,
    Idle,
    Disabled,
}

#[derive(Debug, Error)]
pub enum ClusterError {
    #[error("cluster not found: {0}")]
    NotFound(String),
    #[error("cluster already exists: {0}")]
    AlreadyExists(String),
    #[error("cluster is disabled: {0}")]
    Disabled(String),
    #[error("storage error: {0}")]
    Storage(#[from] StorageError),
    #[error("binding error: {0}")]
    Binding(#[from] BindingError),
}

pub type Result<T> = std::result::Result<T, ClusterError>;
