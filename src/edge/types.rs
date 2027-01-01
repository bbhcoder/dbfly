use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerNode {
    pub node_id: String,
    pub url: String,
    pub secret: String,
    #[serde(default = "default_true")]
    pub healthy: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncRule {
    pub id: String,
    pub src_cluster: String,
    pub src_db: String,
    pub src_tb: String,
    pub target_node: Option<String>,
    pub target_cluster: String,
    pub target_db: String,
    pub target_tb: String,
    pub webhook_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MutationEvent {
    pub origin_node: String,
    pub hop: u8,
    pub cluster: String,
    pub db: String,
    pub tb: String,
    pub action: String,
    pub row_id: u64,
    pub fields: Option<Value>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EdgeStatus {
    pub node_id: String,
    pub peers_count: usize,
    pub routes_count: usize,
    pub sync_rules_count: usize,
}
