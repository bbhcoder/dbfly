use crate::api::cmd::types::{cmd_err, map_auth, req_str, CmdResult};
use crate::api::http::dto::{map_err, AppState};
use crate::auth::Permission;
use axum::http::StatusCode;
use serde_json::{json, Value};

pub fn handle_index(state: &AppState, token: &str, action: &str, p: &Value) -> CmdResult {
    if action.to_lowercase() != "create" {
        return Err(cmd_err(StatusCode::BAD_REQUEST, "unknown index action (use create)"));
    }
    let (cid, db, tb, col) = (req_str(p, "cluster")?, req_str(p, "db")?, req_str(p, "tb")?, req_str(p, "col")?);
    let role = state
        .auth
        .lock()
        .unwrap()
        .authorize(token, cid, Some(db), Some(tb), Permission::Write)
        .map_err(map_auth)?;
    let indexed = state
        .manager
        .lock()
        .unwrap()
        .create_index(cid, db, tb, col, &role)
        .map_err(map_err)?;
    Ok(json!({ "indexed": indexed, "col": col }))
}
