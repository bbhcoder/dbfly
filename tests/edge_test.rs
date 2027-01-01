use axum::{routing::post, Json, Router};
use dbfly::edge::{MutationEvent, OperationUnit, OrchestratorUnit, PeerNode, SyncRule};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;

#[tokio::test]
async fn test_edge_orchestrator_forward_loop_and_async_sync() {
    let received: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(Vec::new()));
    let rec_clone = Arc::clone(&received);

    let app = Router::new().route(
        "/v1/exec",
        post(move |Json(body): Json<Value>| {
            let r = Arc::clone(&rec_clone);
            async move {
                r.lock().unwrap().push(body.clone());
                Json(json!({ "ok": true, "data": { "echo_hop": body["payload"]["_hop"] } }))
            }
        }),
    );

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap(); });

    let orch = OrchestratorUnit::new("node-1");
    orch.add_peer(PeerNode {
        node_id: "node-2".into(),
        url: format!("http://{addr}"),
        secret: "root_token".into(),
        healthy: true,
    });
    orch.set_route("remote_shop", "node-2");
    orch.add_sync_rule(SyncRule {
        id: "r1".into(),
        src_cluster: "local_shop".into(),
        src_db: "sales".into(),
        src_tb: "orders".into(),
        target_node: Some("node-2".into()),
        target_cluster: "backup_shop".into(),
        target_db: "sales".into(),
        target_tb: "orders".into(),
        webhook_url: None,
    });

    let op = OperationUnit::new(orch.clone());

    let res = op.forward_exec("remote_shop", json!({
        "token": "root_token", "target": "row", "action": "get", "payload": { "cluster": "remote_shop" }
    })).await.unwrap();
    assert_eq!(res["data"]["echo_hop"], 1);

    let loop_err = op.forward_exec("remote_shop", json!({
        "token": "root_token", "target": "row", "action": "get", "payload": { "cluster": "remote_shop", "_hop": 2 }
    })).await;
    assert!(loop_err.is_err());

    op.emit_mutation(MutationEvent {
        origin_node: "node-1".into(),
        hop: 0,
        cluster: "local_shop".into(),
        db: "sales".into(),
        tb: "orders".into(),
        action: "create".into(),
        row_id: 42,
        fields: Some(json!({ "total": { "Int": 900 } })),
    });

    tokio::time::sleep(std::time::Duration::from_millis(120)).await;
    let logs = received.lock().unwrap();
    assert_eq!(logs.len(), 2);
    assert_eq!(logs[1]["payload"]["cluster"], "backup_shop");
    assert_eq!(logs[1]["payload"]["row"], 42);
}
