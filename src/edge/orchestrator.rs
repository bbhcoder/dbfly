use crate::edge::persist::{load_state, save_state, OrchestratorState};
use crate::edge::types::{EdgeStatus, PeerNode, SyncRule};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};

#[derive(Clone)]
pub struct OrchestratorUnit {
    node_id: String,
    persist_path: Option<PathBuf>,
    inner: Arc<RwLock<OrchestratorState>>,
}

impl OrchestratorUnit {
    pub fn new(node_id: impl Into<String>) -> Self {
        Self {
            node_id: node_id.into(),
            persist_path: None,
            inner: Arc::new(RwLock::new(OrchestratorState::default())),
        }
    }

    pub fn load_or_init(node_id: impl Into<String>, path: PathBuf) -> Self {
        let state = load_state(&path);
        Self {
            node_id: node_id.into(),
            persist_path: Some(path),
            inner: Arc::new(RwLock::new(state)),
        }
    }

    fn flush(&self, st: &OrchestratorState) {
        if let Some(ref p) = self.persist_path {
            save_state(p, st);
        }
    }

    pub fn node_id(&self) -> &str { &self.node_id }

    pub fn add_peer(&self, peer: PeerNode) {
        let mut st = self.inner.write().unwrap();
        st.peers.insert(peer.node_id.clone(), peer);
        self.flush(&st);
    }

    pub fn list_peers(&self) -> Vec<PeerNode> {
        self.inner.read().unwrap().peers.values().cloned().collect()
    }

    pub fn set_peer_health(&self, node_id: &str, healthy: bool) {
        let mut st = self.inner.write().unwrap();
        if let Some(p) = st.peers.get_mut(node_id) {
            p.healthy = healthy;
            self.flush(&st);
        }
    }

    pub fn set_route(&self, cluster: impl Into<String>, node_id: impl Into<String>) {
        let mut st = self.inner.write().unwrap();
        st.routes.insert(cluster.into(), node_id.into());
        self.flush(&st);
    }

    pub fn list_routes(&self) -> HashMap<String, String> {
        self.inner.read().unwrap().routes.clone()
    }

    pub fn resolve_peer(&self, cluster: &str) -> Option<PeerNode> {
        let st = self.inner.read().unwrap();
        let nid = st.routes.get(cluster)?;
        if nid == &self.node_id { return None; }
        st.peers.get(nid).cloned()
    }

    pub fn get_peer(&self, node_id: &str) -> Option<PeerNode> {
        self.inner.read().unwrap().peers.get(node_id).cloned()
    }

    pub fn add_sync_rule(&self, rule: SyncRule) {
        let mut st = self.inner.write().unwrap();
        st.sync_rules.retain(|r| r.id != rule.id);
        st.sync_rules.push(rule);
        self.flush(&st);
    }

    pub fn matching_sync_rules(&self, cluster: &str, db: &str, tb: &str) -> Vec<SyncRule> {
        self.inner.read().unwrap().sync_rules.iter()
            .filter(|r| r.src_cluster == cluster && r.src_db == db && r.src_tb == tb)
            .cloned().collect()
    }

    pub fn status(&self) -> EdgeStatus {
        let st = self.inner.read().unwrap();
        EdgeStatus {
            node_id: self.node_id.clone(),
            peers_count: st.peers.len(),
            routes_count: st.routes.len(),
            sync_rules_count: st.sync_rules.len(),
        }
    }
}
