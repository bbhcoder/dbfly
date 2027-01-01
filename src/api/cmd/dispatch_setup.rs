use crate::api::cmd::types::{cmd_err, map_auth, CmdResult};
use crate::api::http::dto::AppState;
use crate::config::RuntimeConfig;
use axum::http::StatusCode;
use serde_json::{json, Value};

fn cfg_path(p: &Value) -> String {
    p.get("path")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| std::env::var("DBFLY_CONFIG").unwrap_or_else(|_| "dbfly.toml".into()))
}

pub fn handle_setup(state: &AppState, token: &str, action: &str, p: &Value) -> CmdResult {
    let auth = state.auth.lock().unwrap();
    let caller = auth.authenticate(token).map_err(map_auth)?;
    if !caller.is_root {
        return Err(cmd_err(StatusCode::FORBIDDEN, "root required for setup"));
    }
    let path = cfg_path(p);

    match action.to_lowercase().as_str() {
        "init" => {
            let mut cfg = RuntimeConfig::default();
            cfg.apply_patch(p);
            cfg.save(&path).map_err(|e| cmd_err(StatusCode::INTERNAL_SERVER_ERROR, e))?;
            Ok(json!({ "saved": true, "path": path, "config": cfg }))
        }
        "get" | "show" => {
            let cfg = RuntimeConfig::load_or_default(&path);
            Ok(json!({ "path": path, "config": cfg }))
        }
        "set" | "update" => {
            let mut cfg = RuntimeConfig::load_or_default(&path);
            cfg.apply_patch(p);
            cfg.save(&path).map_err(|e| cmd_err(StatusCode::INTERNAL_SERVER_ERROR, e))?;
            Ok(json!({ "updated": true, "restart_required": true, "path": path, "config": cfg }))
        }
        _ => Err(cmd_err(StatusCode::BAD_REQUEST, "unknown setup action (use init, get, set)")),
    }
}
