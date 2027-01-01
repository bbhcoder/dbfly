use crate::edge::orchestrator::OrchestratorUnit;
use crate::edge::types::{MutationEvent, SyncRule};
use reqwest::Client;
use serde_json::{json, Value};
use std::time::Duration;
use tokio::sync::mpsc::{self, UnboundedSender};

pub const MAX_HOPS: u8 = 2;

#[derive(Clone)]
pub struct OperationUnit {
    orchestrator: OrchestratorUnit,
    client: Client,
    tx: UnboundedSender<MutationEvent>,
}

impl OperationUnit {
    pub fn new(orchestrator: OrchestratorUnit) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(5))
            .build()
            .unwrap_or_else(|_| Client::new());
        let (tx, mut rx) = mpsc::unbounded_channel::<MutationEvent>();
        let orch_bg = orchestrator.clone();
        let cli_bg = client.clone();

        tokio::spawn(async move {
            while let Some(ev) = rx.recv().await {
                if ev.hop >= MAX_HOPS {
                    continue;
                }
                let rules = orch_bg.matching_sync_rules(&ev.cluster, &ev.db, &ev.tb);
                for rule in rules {
                    dispatch_sync(&orch_bg, &cli_bg, &ev, &rule).await;
                }
            }
        });

        Self { orchestrator, client, tx }
    }

    pub fn emit_mutation(&self, ev: MutationEvent) {
        let _ = self.tx.send(ev);
    }

    pub async fn forward_exec(&self, cluster: &str, mut body: Value) -> Result<Value, String> {
        let hop = body.pointer("/payload/_hop").and_then(|v| v.as_u64()).unwrap_or(0) as u8;
        if hop >= MAX_HOPS {
            return Err("max hop limit reached (loop prevented)".into());
        }
        let peer = self.orchestrator.resolve_peer(cluster).ok_or("no remote route")?;
        if !peer.healthy {
            return Err(format!("peer {} unreachable (circuit open)", peer.node_id));
        }
        if let Some(p) = body.get_mut("payload").and_then(|v| v.as_object_mut()) {
            p.insert("_hop".into(), json!(hop + 1));
            p.insert("_origin".into(), json!(self.orchestrator.node_id()));
        }
        let url = format!("{}/v1/exec", peer.url.trim_end_matches('/'));
        match self.client.post(&url).json(&body).send().await {
            Ok(resp) => resp.json::<Value>().await.map_err(|e| e.to_string()),
            Err(e) => {
                self.orchestrator.set_peer_health(&peer.node_id, false);
                Err(format!("forward failed to {}: {e}", peer.node_id))
            }
        }
    }
}

async fn dispatch_sync(orch: &OrchestratorUnit, cli: &Client, ev: &MutationEvent, rule: &SyncRule) {
    if let Some(ref wh) = rule.webhook_url {
        let _ = cli.post(wh).json(ev).send().await;
    }
    if let Some(ref tnode) = rule.target_node {
        if let Some(peer) = orch.get_peer(tnode) {
            if !peer.healthy {
                return;
            }
            let payload = json!({
                "cluster": rule.target_cluster,
                "db": rule.target_db,
                "tb": rule.target_tb,
                "row": ev.row_id,
                "fields": ev.fields,
                "_hop": ev.hop + 1,
                "_origin": orch.node_id()
            });
            let body = json!({ "token": peer.secret, "target": "row", "action": ev.action, "payload": payload });
            let url = format!("{}/v1/exec", peer.url.trim_end_matches('/'));
            if cli.post(&url).json(&body).send().await.is_err() {
                orch.set_peer_health(&peer.node_id, false);
            }
        }
    }
}
