use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Permission {
    Read = 1,
    Write = 2,
    Admin = 3,
}

impl Permission {
    pub fn parse(s: &str) -> std::result::Result<Self, AuthError> {
        match s.to_lowercase().as_str() {
            "read" => Ok(Self::Read),
            "write" => Ok(Self::Write),
            "admin" => Ok(Self::Admin),
            _ => Err(AuthError::InvalidInput(format!("invalid permission: {s}"))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scope {
    pub cluster: String,
    pub db: Option<String>,
    pub table: Option<String>,
}

impl Scope {
    pub fn parse(s: &str) -> std::result::Result<Self, AuthError> {
        let parts: Vec<&str> = s.split('/').filter(|p| !p.is_empty()).collect();
        match parts.as_slice() {
            [c] => Ok(Self { cluster: (*c).into(), db: None, table: None }),
            [c, d] => Ok(Self { cluster: (*c).into(), db: Some((*d).into()), table: None }),
            [c, d, t] => Ok(Self { cluster: (*c).into(), db: Some((*d).into()), table: Some((*t).into()) }),
            _ => Err(AuthError::InvalidInput(format!("invalid scope: {s}"))),
        }
    }

    pub fn covers(&self, cluster: &str, db: Option<&str>, table: Option<&str>) -> bool {
        if self.cluster != "*" && self.cluster != cluster {
            return false;
        }
        if let Some(ref s_db) = self.db {
            if db != Some(s_db.as_str()) {
                return false;
            }
        }
        if let Some(ref s_tb) = self.table {
            if table != Some(s_tb.as_str()) {
                return false;
            }
        }
        true
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Grant {
    pub scope: Scope,
    pub perm: Permission,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub username: String,
    pub token: String,
    pub is_root: bool,
    pub grants: Vec<Grant>,
}

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("unauthorized")]
    Unauthorized,
    #[error("forbidden")]
    Forbidden,
    #[error("user already exists: {0}")]
    UserExists(String),
    #[error("user not found: {0}")]
    UserNotFound(String),
    #[error("{0}")]
    InvalidInput(String),
}

pub type Result<T> = std::result::Result<T, AuthError>;
