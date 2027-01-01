use dbfly::api::cmd::exec_handler;
use dbfly::api::cmd::types::ExecReq;
use dbfly::api::{AppState, WsHub};
use dbfly::auth::AuthManager;
use dbfly::cluster::ClusterManager;
use dbfly::storage::StorageEngine;
use axum::extract::State;
use axum::Json;
use serde_json::json;
use std::sync::{Arc, Mutex};
use tempfile::tempdir;

async fn exec(state: &AppState, token: &str, target: &str, action: &str, payload: serde_json::Value) -> Result<serde_json::Value, u16> {
    let req = ExecReq { token: token.into(), target: target.into(), action: action.into(), payload };
    match exec_handler(State(state.clone()), Json(req)).await {
        Ok(Json(res)) => Ok(res.data),
        Err((code, _)) => Err(code.as_u16()),
    }
}

#[tokio::test]
async fn test_rbac_hierarchy_and_7_targets() {
    let dir = tempdir().unwrap();
    let engine = StorageEngine::open(dir.path()).unwrap();
    let auth = Arc::new(Mutex::new(AuthManager::load_or_init(&engine)));
    let manager = Arc::new(Mutex::new(ClusterManager::new(engine)));
    let state = AppState::new(manager, auth, WsHub::new(), "test-node");

    exec(&state, "root_token", "user", "create", json!({ "username": "ali", "token": "ali_tk" })).await.unwrap();
    exec(&state, "root_token", "user", "grant", json!({ "username": "ali", "scope": "shop/sales/orders", "perm": "read" })).await.unwrap();
    exec(&state, "root_token", "user", "create", json!({ "username": "sara", "token": "sara_tk" })).await.unwrap();
    exec(&state, "root_token", "user", "grant", json!({ "username": "sara", "scope": "shop", "perm": "write" })).await.unwrap();

    exec(&state, "sara_tk", "row", "create", json!({
        "cluster": "shop", "db": "sales", "tb": "orders", "row": 1,
        "fields": { "total": { "Int": 500 }, "note": { "Text": "ok" } }
    })).await.unwrap();

    let ali_read = exec(&state, "ali_tk", "row", "get", json!({ "cluster": "shop", "db": "sales", "tb": "orders", "row": 1 })).await.unwrap();
    assert_eq!(ali_read["found"], true);

    let ali_write = exec(&state, "ali_tk", "field", "up", json!({
        "cluster": "shop", "db": "sales", "tb": "orders", "row": 1, "col": "total", "val": { "Int": 999 }
    })).await;
    assert_eq!(ali_write, Err(403));

    let ali_other_db = exec(&state, "ali_tk", "row", "get", json!({ "cluster": "shop", "db": "hr", "tb": "staff", "row": 1 })).await;
    assert_eq!(ali_other_db, Err(403));

    exec(&state, "sara_tk", "field", "up", json!({
        "cluster": "shop", "db": "sales", "tb": "orders", "row": 1, "col": "total", "val": { "Int": 750 }
    })).await.unwrap();

    let scan = exec(&state, "ali_tk", "col", "scan", json!({ "cluster": "shop", "db": "sales", "tb": "orders", "col": "total" })).await.unwrap();
    assert_eq!(scan["entries"][0][1]["Int"], 750);
}
