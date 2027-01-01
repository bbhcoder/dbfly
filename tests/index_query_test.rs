use dbfly::api::cmd::dispatch_index::handle_index;
use dbfly::api::cmd::dispatch_query::handle_query;
use dbfly::api::cmd::dispatch_tx::handle_tx;
use dbfly::api::{AppState, WsHub};
use dbfly::auth::AuthManager;
use dbfly::cluster::ClusterManager;
use dbfly::storage::StorageEngine;
use serde_json::json;
use std::sync::{Arc, Mutex};
use tempfile::tempdir;

#[tokio::test]
async fn test_secondary_index_auto_maintenance_and_query_plan() {
    let dir = tempdir().unwrap();
    let engine = StorageEngine::open(dir.path()).unwrap();
    let auth = Arc::new(Mutex::new(AuthManager::load_or_init(&engine)));
    let mut mgr = ClusterManager::new(engine);
    mgr.create_cluster("shop", 100).unwrap();

    let state = AppState::new(Arc::new(Mutex::new(mgr)), auth, WsHub::new(), "node-1");

    handle_tx(&state, "root_token", "commit", &json!({
        "cluster": "shop",
        "ops": [
            { "op": "put", "db": "core", "tb": "items", "row": 1, "fields": { "price": { "Int": 100 } } },
            { "op": "put", "db": "core", "tb": "items", "row": 2, "fields": { "price": { "Int": 500 } } },
            { "op": "put", "db": "core", "tb": "items", "row": 3, "fields": { "price": { "Int": 900 } } }
        ]
    })).unwrap();

    let idx = handle_index(&state, "root_token", "create", &json!({
        "cluster": "shop", "db": "core", "tb": "items", "col": "price"
    })).unwrap();
    assert_eq!(idx["indexed"], 3);

    handle_tx(&state, "root_token", "commit", &json!({
        "cluster": "shop",
        "ops": [
            { "op": "put", "db": "core", "tb": "items", "row": 2, "fields": { "price": { "Int": 1200 } } },
            { "op": "delete", "db": "core", "tb": "items", "row": 1 }
        ]
    })).unwrap();

    let res = handle_query(&state, "root_token", "select", &json!({
        "cluster": "shop", "db": "core", "tb": "items",
        "where": [{ "col": "price", "op": "gte", "val": { "Int": 900 } }]
    })).unwrap();
    assert_eq!(res["count"], 2);

    let old_val = handle_query(&state, "root_token", "select", &json!({
        "cluster": "shop", "db": "core", "tb": "items",
        "where": [{ "col": "price", "op": "eq", "val": { "Int": 500 } }]
    })).unwrap();
    assert_eq!(old_val["count"], 0);
}
