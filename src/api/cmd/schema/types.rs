use crate::api::cmd::types::{cmd_err, CmdErr};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ColSpec {
    pub name: String,
    pub col_type: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TableSpec {
    pub name: String,
    pub columns: Vec<ColSpec>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SchemaDoc {
    pub version: u64,
    pub tables: Vec<TableSpec>,
}

pub fn load_schema_doc(p: &Value, cid: &str, db: &str) -> Result<SchemaDoc, CmdErr> {
    if let Some(inline) = p.get("schema") {
        return serde_json::from_value(inline.clone())
            .map_err(|e| cmd_err(StatusCode::BAD_REQUEST, format!("invalid schema: {e}")));
    }
    let path = p
        .get("path")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("./schemas/{cid}_{db}.json"));
    let raw = fs::read_to_string(&path)
        .map_err(|e| cmd_err(StatusCode::BAD_REQUEST, format!("cannot read {path}: {e}")))?;
    serde_json::from_str(&raw)
        .map_err(|e| cmd_err(StatusCode::BAD_REQUEST, format!("invalid json in {path}: {e}")))
}
