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

async fn exec(state: &AppState, target: &str, action: &str, payload: serde_json::Value) -> serde_json::Value {
    let req = ExecReq { token: "root_token".into(), target: target.into(), action: action.into(), payload };
    exec_handler(State(state.clone()), Json(req)).await.unwrap().0.data
}

#[tokio::test]
async fn test_query_select_update_delete_and_logs() {
    let dir = tempdir().unwrap();
    let engine = StorageEngine::open(dir.path()).unwrap();
    let auth = Arc::new(Mutex::new(AuthManager::load_or_init(&engine)));
    let manager = Arc::new(Mutex::new(ClusterManager::new(engine)));
    let state = AppState::new(manager, auth, WsHub::new(), "test-node");

    for (rid, name, price, status) in [(1, "pen", 100, "paid"), (2, "book", 500, "paid"), (3, "bag", 900, "pending")] {
        exec(&state, "row", "create", json!({
            "cluster": "q1", "db": "shop", "tb": "orders", "row": rid,
            "fields": { "name": { "Text": name }, "price": { "Int": price }, "status": { "Text": status } }
        })).await;
    }

    let sel = exec(&state, "query", "SELECT", json!({
        "cluster": "q1", "db": "shop", "tb": "orders",
        "where": [{ "col": "status", "op": "eq", "val": { "Text": "paid" } }, { "col": "price", "op": "gte", "val": { "Int": 200 } }],
        "sort_by": "price", "order": "desc"
    })).await;
    assert_eq!(sel["count"], 1);
    assert_eq!(sel["rows"][0]["row_id"], 2);

    let upd = exec(&state, "query", "UPDATE", json!({
        "cluster": "q1", "db": "shop", "tb": "orders",
        "where": [{ "col": "status", "op": "eq", "val": { "Text": "pending" } }],
        "set": { "status": { "Text": "paid" } }
    })).await;
    assert_eq!(upd["updated"], 1);

    let del = exec(&state, "query", "DELETE", json!({
        "cluster": "q1", "db": "shop", "tb": "orders",
        "where": [{ "col": "price", "op": "lt", "val": { "Int": 200 } }]
    })).await;
    assert_eq!(del["deleted"], 1);

    let out_path = dir.path().join("exports/orders_log.txt");
    let out_str = out_path.to_str().unwrap();
    let log_tb = exec(&state, "logs", "table", json!({
        "cluster": "q1", "db": "shop", "tb": "orders", "out_file": out_str
    })).await;
    assert_eq!(log_tb["total_rows"], 2);
    assert_eq!(log_tb["logged_to"], out_str);
    assert!(log_tb["logged_at"].as_str().unwrap().ends_with('Z'));

    let file_text = fs::read_to_string(&out_path).unwrap();
    assert!(file_text.contains("[logs.table]"));
    assert!(file_text.contains("book"));

    let log_col = exec(&state, "logs", "col", json!({ "cluster": "q1", "db": "shop", "tb": "orders", "col": "name" })).await;
    assert_eq!(log_col["count"], 2);

    let log_schema = exec(&state, "logs", "schema", json!({ "cluster": "q1", "db": "shop", "tb": "orders" })).await;
    assert_eq!(log_schema["table_name"], "orders");
}
