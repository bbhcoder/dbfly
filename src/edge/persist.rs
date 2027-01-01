use crate::edge::types::{PeerNode, SyncRule};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Default, Serialize, Deserialize)]
pub struct OrchestratorState {
    pub peers: HashMap<String, PeerNode>,
    pub routes: HashMap<String, String>,
    pub sync_rules: Vec<SyncRule>,
}

pub fn load_state(path: &Path) -> OrchestratorState {
    if !path.exists() {
        return OrchestratorState::default();
    }
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_state(path: &Path, state: &OrchestratorState) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(raw) = serde_json::to_string_pretty(state) {
        let _ = fs::write(path, raw);
    }
}
