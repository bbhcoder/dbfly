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

async fn exec(state: &AppState, target: &str, action: &str, payload: serde_json::Value) -> Result<serde_json::Value, u16> {
    let req = ExecReq { token: "root_token".into(), target: target.into(), action: action.into(), payload };
    match exec_handler(State(state.clone()), Json(req)).await {
        Ok(Json(res)) => Ok(res.data),
        Err((code, _)) => Err(code.as_u16()),
    }
}

#[tokio::test]
async fn test_schema_apply_version_guard_and_precheck() {
    let dir = tempdir().unwrap();
    let engine = StorageEngine::open(dir.path()).unwrap();
    let auth = Arc::new(Mutex::new(AuthManager::load_or_init(&engine)));
    let manager = Arc::new(Mutex::new(ClusterManager::new(engine)));
    let state = AppState::new(manager, auth, WsHub::new(), "test-node");

    let v1 = json!({
        "version": 1,
        "tables": [{ "name": "items", "columns": [{ "name": "code", "col_type": "text" }] }]
    });
    exec(&state, "schema", "apply", json!({ "cluster": "s1", "db": "main", "schema": v1 })).await.unwrap();

    exec(&state, "field", "add", json!({
        "cluster": "s1", "db": "main", "tb": "items", "row": 1, "col": "code", "val": { "Text": "ABC" }
    })).await.unwrap();

    let bad_v5 = json!({
        "version": 5,
        "tables": [{ "name": "items", "columns": [{ "name": "code", "col_type": "int" }] }]
    });
    let pre = exec(&state, "schema", "precheck", json!({ "cluster": "s1", "db": "main", "schema": bad_v5 })).await.unwrap();
    assert_eq!(pre["safe"], false);

    let blocked = exec(&state, "schema", "apply", json!({ "cluster": "s1", "db": "main", "schema": bad_v5 })).await;
    assert_eq!(blocked, Err(409));

    let good_v5 = json!({
        "version": 5,
        "tables": [{ "name": "items", "columns": [
            { "name": "code", "col_type": "text" },
            { "name": "price", "col_type": "int" }
        ]}]
    });
    exec(&state, "schema", "apply", json!({ "cluster": "s1", "db": "main", "schema": good_v5 })).await.unwrap();

    let inspected = exec(&state, "schema", "inspect", json!({ "cluster": "s1", "db": "main", "tb": "items" })).await.unwrap();
    assert_eq!(inspected["columns"].as_object().unwrap().len(), 2);
}
