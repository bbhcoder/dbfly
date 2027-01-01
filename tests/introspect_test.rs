use axum::extract::State;
use axum::Json;
use dbfly::api::cmd::exec_handler;
use dbfly::api::cmd::types::ExecReq;
use dbfly::api::{AppState, WsHub};
use dbfly::auth::AuthManager;
use dbfly::cluster::ClusterManager;
use dbfly::storage::StorageEngine;
use serde_json::json;
use std::sync::{Arc, Mutex};
use tempfile::tempdir;

async fn exec(state: &AppState, target: &str, action: &str, payload: serde_json::Value) -> serde_json::Value {
    let req = ExecReq { token: "root_token".into(), target: target.into(), action: action.into(), payload };
    exec_handler(State(state.clone()), Json(req)).await.unwrap().0.data
}

#[tokio::test]
async fn test_global_stats_table_info_and_user_report() {
    let dir = tempdir().unwrap();
    let engine = StorageEngine::open(dir.path()).unwrap();
    let auth = Arc::new(Mutex::new(AuthManager::load_or_init(&engine)));
    let manager = Arc::new(Mutex::new(ClusterManager::new(engine)));
    let state = AppState::new(manager, auth, WsHub::new(), "test-node");

    exec(&state, "user", "create", json!({ "username": "dev1", "token": "tk1" })).await;
    exec(&state, "user", "grant", json!({ "username": "dev1", "scope": "c1/sales", "perm": "write" })).await;

    exec(&state, "row", "create", json!({
        "cluster": "c1", "db": "sales", "tb": "orders", "row": 10,
        "fields": { "code": { "Text": "A1" }, "price": { "Int": 500 } }
    })).await;
    exec(&state, "row", "create", json!({
        "cluster": "c1", "db": "sales", "tb": "orders", "row": 20,
        "fields": { "code": { "Text": "A2" }, "price": { "Int": 800 } }
    })).await;

    let global = exec(&state, "cluster", "report", json!({})).await;
    assert_eq!(global["cluster_count"], 1);
    assert_eq!(global["total_rows"], 2);
    assert!(global["total_bytes"].as_u64().unwrap() > 0);

    let tb_info = exec(&state, "tb", "info", json!({ "cluster": "c1", "db": "sales", "tb": "orders" })).await;
    assert_eq!(tb_info["columns"], json!(["code", "price"]));
    assert_eq!(tb_info["row_ids"], json!([10, 20]));

    let urep = exec(&state, "user", "report", json!({})).await;
    assert_eq!(urep["user_count"], 2);
}
