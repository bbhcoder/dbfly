use crate::api::cmd::types::{cmd_err, map_auth, req_str, CmdResult};
use crate::api::http::dto::{map_err, AppState};
use crate::cluster::query::join::JoinKind;
use crate::cluster::query::types::QuerySpec;
use crate::edge::{PeerNode, SyncRule};
use axum::http::StatusCode;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;

#[derive(Deserialize)]
struct SandboxSource {
    alias: String,
    cluster: String,
    db: String,
    tb: String,
    #[serde(default)]
    spec: QuerySpec,
}

pub fn handle_edge(state: &AppState, token: &str, action: &str, p: &Value) -> CmdResult {
    let act = action.to_lowercase();
    if act == "sandbox.join" {
        let kind: JoinKind = serde_json::from_value(p.get("kind").cloned().unwrap_or(json!("inner"))).unwrap_or_default();
        let rows = state.sandbox.join_tables(
            token,
            req_str(p, "left_alias")?,
            req_str(p, "left_on")?,
            req_str(p, "right_alias")?,
            req_str(p, "right_on")?,
            kind,
        ).map_err(|e| cmd_err(StatusCode::UNAUTHORIZED, e))?;
        return Ok(json!({ "count": rows.len(), "rows": rows }));
    }
    if act == "sandbox.drop" && token.starts_with("sbx_") {
        return Ok(json!({ "dropped": state.sandbox.drop_session(token) }));
    }

    let auth = state.auth.lock().unwrap();
    let caller = auth.authenticate(token).map_err(map_auth)?;
    if !caller.is_root {
        return Err(cmd_err(StatusCode::FORBIDDEN, "root required for edge"));
    }
    drop(auth);

    match act.as_str() {
        "peer.add" => {
            let peer = PeerNode {
                node_id: req_str(p, "node_id")?.into(),
                url: req_str(p, "url")?.into(),
                secret: p.get("secret").and_then(|v| v.as_str()).unwrap_or("root_token").into(),
                healthy: true,
            };
            state.orchestrator.add_peer(peer.clone());
            Ok(json!({ "added": true, "peer": peer }))
        }
        "peer.list" => Ok(json!({ "peers": state.orchestrator.list_peers() })),
        "route.set" => {
            let (cid, nid) = (req_str(p, "cluster")?, req_str(p, "node_id")?);
            state.orchestrator.set_route(cid, nid);
            Ok(json!({ "routed": true, "cluster": cid, "node_id": nid }))
        }
        "route.list" => Ok(json!({ "routes": state.orchestrator.list_routes() })),
        "sync.add" => {
            let rule: SyncRule = serde_json::from_value(p.clone()).map_err(|e| cmd_err(StatusCode::BAD_REQUEST, e))?;
            state.orchestrator.add_sync_rule(rule.clone());
            Ok(json!({ "added": true, "rule": rule }))
        }
        "sandbox.create" => {
            let ttl = p.get("ttl_secs").and_then(|v| v.as_u64()).unwrap_or(60);
            let sources: Vec<SandboxSource> = serde_json::from_value(p.get("sources").cloned().unwrap_or(json!([])))
                .map_err(|e| cmd_err(StatusCode::BAD_REQUEST, e))?;
            let mut mgr = state.manager.lock().unwrap();
            let mut copied = HashMap::new();
            for s in sources {
                let rows = mgr.query_select(&s.cluster, &s.db, &s.tb, "root", &s.spec).map_err(map_err)?;
                copied.insert(s.alias, rows);
            }
            let count = copied.len();
            let (sbx_token, expires_at) = state.sandbox.create_session(ttl, copied);
            Ok(json!({ "sandbox_token": sbx_token, "expires_at": expires_at, "tables_copied": count }))
        }
        "status" => Ok(json!(state.orchestrator.status())),
        _ => Err(cmd_err(StatusCode::BAD_REQUEST, "unknown edge action")),
    }
}
