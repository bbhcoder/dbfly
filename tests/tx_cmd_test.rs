use dbfly::api::cmd::dispatch_tx::handle_tx;
use dbfly::api::{AppState, WsHub};
use dbfly::auth::AuthManager;
use dbfly::cluster::field_ops::table_id_for;
use dbfly::cluster::ClusterManager;
use dbfly::storage::{FieldValue, StorageEngine};
use serde_json::json;
use std::sync::{Arc, Mutex};
use tempfile::tempdir;

#[tokio::test]
async fn test_tx_atomic_commit_and_rollback_on_error() {
    let dir = tempdir().unwrap();
    let engine = StorageEngine::open(dir.path()).unwrap();
    let auth = Arc::new(Mutex::new(AuthManager::load_or_init(&engine)));
    let mut mgr = ClusterManager::new(engine);
    mgr.create_cluster("bank", 100).unwrap();
    mgr.add_field("bank", "core", "wallets", 1, "root", "balance", FieldValue::Int(100)).unwrap();

    let state = AppState::new(Arc::new(Mutex::new(mgr)), auth, WsHub::new(), "node-1");

    let ok = handle_tx(&state, "root_token", "commit", &json!({
        "cluster": "bank",
        "ops": [
            { "op": "put", "db": "core", "tb": "wallets", "row": 1, "fields": { "balance": { "Int": 50 } } },
            { "op": "put", "db": "core", "tb": "ledger", "row": 10, "fields": { "delta": { "Int": -50 } } }
        ]
    })).unwrap();
    assert_eq!(ok["committed"], 2);

    let fail = handle_tx(&state, "root_token", "commit", &json!({
        "cluster": "bank",
        "ops": [
            { "op": "put", "db": "core", "tb": "ledger", "row": 11, "fields": { "delta": { "Int": -20 } } },
            { "op": "put", "db": "core", "tb": "wallets", "row": 1, "fields": { "balance": { "Text": "invalid_type" } } }
        ]
    }));
    assert!(fail.is_err());

    let mut mgr = state.manager.lock().unwrap();
    let tid_ledger = table_id_for("core", "ledger");
    assert!(mgr.get_row("bank", tid_ledger, 11, "root").unwrap().is_none());
    let tid_wallets = table_id_for("core", "wallets");
    assert_eq!(
        mgr.get_row("bank", tid_wallets, 1, "root").unwrap().unwrap().get("balance"),
        Some(&FieldValue::Int(50))
    );
}
