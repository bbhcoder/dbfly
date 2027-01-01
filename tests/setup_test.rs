use axum::extract::State;
use axum::Json;
use dbfly::api::cmd::exec_handler;
use dbfly::api::cmd::types::ExecReq;
use dbfly::api::{AppState, WsHub};
use dbfly::auth::AuthManager;
use dbfly::cluster::ClusterManager;
use dbfly::storage::StorageEngine;
use serde_json::json;
use std::fs;
use std::sync::{Arc, Mutex};
use tempfile::tempdir;

async fn exec(state: &AppState, action: &str, payload: serde_json::Value) -> serde_json::Value {
    let req = ExecReq { token: "root_token".into(), target: "setup".into(), action: action.into(), payload };
    exec_handler(State(state.clone()), Json(req)).await.unwrap().0.data
}

#[tokio::test]
async fn test_setup_init_set_and_get_toml() {
    let dir = tempdir().unwrap();
    let engine = StorageEngine::open_with_budget(dir.path(), 128).unwrap();
    let auth = Arc::new(Mutex::new(AuthManager::load_or_init(&engine)));
    let manager = Arc::new(Mutex::new(ClusterManager::new(engine)));
    let state = AppState::new(manager, auth, WsHub::new(), "test-node");

    let toml_path = dir.path().join("dbfly.toml");
    let p_str = toml_path.to_str().unwrap();

    let init = exec(&state, "init", json!({
        "path": p_str, "node_id": "edge", "http_port": 19080, "grpc_port": 19051, "bind_ipv6": true
    })).await;
    assert_eq!(init["saved"], true);
    assert_eq!(init["config"]["http_port"], 19080);

    let upd = exec(&state, "set", json!({
        "path": p_str, "mode": "cluster", "nodes": 2,
        "http_ports": [19081, 19082], "grpc_ports": [19051, 19052],
        "max_cpu_cores": 3, "max_ram_mb": 256
    })).await;
    assert_eq!(upd["updated"], true);
    assert_eq!(upd["config"]["http_ports"], json!([19081, 19082]));

    let raw = fs::read_to_string(&toml_path).unwrap();
    assert!(raw.contains("bind_ipv6 = true"));
    assert!(raw.contains("19082"));
}
