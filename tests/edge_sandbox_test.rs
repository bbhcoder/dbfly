use dbfly::api::cmd::dispatch_edge::handle_edge;
use dbfly::api::{AppState, WsHub};
use dbfly::auth::AuthManager;
use dbfly::cluster::ClusterManager;
use dbfly::storage::{FieldValue, StorageEngine};
use serde_json::json;
use std::sync::{Arc, Mutex};
use tempfile::tempdir;

#[tokio::test]
async fn test_edge_sandbox_cross_cluster_join_and_ttl() {
    let dir = tempdir().unwrap();
    let engine = StorageEngine::open(dir.path()).unwrap();
    let auth = Arc::new(Mutex::new(AuthManager::load_or_init(&engine)));
    let mut mgr = ClusterManager::new(engine);
    mgr.create_cluster("c_users", 100).unwrap();
    mgr.create_cluster("c_orders", 100).unwrap();

    mgr.add_field("c_users", "d1", "users", 1, "root", "uid", FieldValue::Int(7)).unwrap();
    mgr.add_field("c_users", "d1", "users", 1, "root", "name", FieldValue::Text("Arsalan".into())).unwrap();
    mgr.add_field("c_orders", "d2", "orders", 10, "root", "user_id", FieldValue::Int(7)).unwrap();
    mgr.add_field("c_orders", "d2", "orders", 10, "root", "amount", FieldValue::Int(990)).unwrap();

    let state = AppState::new(Arc::new(Mutex::new(mgr)), auth, WsHub::new(), "edge-1");

    let created = handle_edge(&state, "root_token", "sandbox.create", &json!({
        "ttl_secs": 60,
        "sources": [
            { "alias": "u", "cluster": "c_users", "db": "d1", "tb": "users" },
            { "alias": "o", "cluster": "c_orders", "db": "d2", "tb": "orders" }
        ]
    })).unwrap();
    let sbx_token = created["sandbox_token"].as_str().unwrap();

    let joined = handle_edge(&state, sbx_token, "sandbox.join", &json!({
        "left_alias": "u", "left_on": "uid",
        "right_alias": "o", "right_on": "user_id",
        "kind": "inner"
    })).unwrap();
    assert_eq!(joined["count"], 1);
    assert_eq!(joined["rows"][0]["left"]["name"]["Text"], "Arsalan");
    assert_eq!(joined["rows"][0]["right"]["amount"]["Int"], 990);

    let expired = handle_edge(&state, "root_token", "sandbox.create", &json!({
        "ttl_secs": 0,
        "sources": []
    })).unwrap();
    let exp_token = expired["sandbox_token"].as_str().unwrap();
    let err = handle_edge(&state, exp_token, "sandbox.join", &json!({
        "left_alias": "u", "left_on": "uid", "right_alias": "o", "right_on": "user_id"
    }));
    assert!(err.is_err());
}
