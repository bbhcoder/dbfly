use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DbEvent {
    pub cluster_id: String,
    pub db_name: String,
    pub table_name: String,
    pub kind: String,
    pub payload: Value,
}

impl DbEvent {
    pub fn new(
        cluster_id: impl Into<String>,
        db_name: impl Into<String>,
        table_name: impl Into<String>,
        kind: impl Into<String>,
        payload: Value,
    ) -> Self {
        Self {
            cluster_id: cluster_id.into(),
            db_name: db_name.into(),
            table_name: table_name.into(),
            kind: kind.into(),
            payload,
        }
    }
}
