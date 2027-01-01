use crate::api::cmd::types::{cmd_err, map_auth, req_str, CmdResult};
use crate::api::http::dto::{map_err, AppState};
use crate::auth::Permission;
use crate::cluster::TxOp;
use axum::http::StatusCode;
use serde_json::{json, Value};

pub fn handle_tx(state: &AppState, token: &str, action: &str, p: &Value) -> CmdResult {
    if action.to_lowercase() != "commit" {
        return Err(cmd_err(StatusCode::BAD_REQUEST, "unknown tx action (use commit)"));
    }
    let cid = req_str(p, "cluster")?;
    let ops: Vec<TxOp> = serde_json::from_value(p.get("ops").cloned().unwrap_or(json!([])))
        .map_err(|e| cmd_err(StatusCode::BAD_REQUEST, e))?;
    if ops.is_empty() {
        return Err(cmd_err(StatusCode::BAD_REQUEST, "ops cannot be empty"));
    }

    let auth = state.auth.lock().unwrap();
    let mut role = String::new();
    for op in &ops {
        let (db, tb) = match op {
            TxOp::Put { db, tb, .. } | TxOp::Delete { db, tb, .. } => (db.as_str(), tb.as_str()),
        };
        role = auth.authorize(token, cid, Some(db), Some(tb), Permission::Write).map_err(map_auth)?;
    }
    drop(auth);

    let mut mgr = state.manager.lock().unwrap();
    let committed = mgr.exec_tx(cid, &role, &ops).map_err(map_err)?;
    Ok(json!({ "committed": committed }))
}
