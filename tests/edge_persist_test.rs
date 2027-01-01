use dbfly::edge::{OrchestratorUnit, PeerNode, SyncRule};
use tempfile::tempdir;

#[test]
fn test_orchestrator_state_persists_across_restart() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("edge_state.json");

    {
        let orch = OrchestratorUnit::load_or_init("node-1", path.clone());
        orch.add_peer(PeerNode {
            node_id: "node-2".into(),
            url: "http://127.0.0.1:19082".into(),
            secret: "root_token".into(),
            healthy: true,
        });
        orch.set_route("shop", "node-2");
        orch.add_sync_rule(SyncRule {
            id: "r1".into(),
            src_cluster: "c1".into(),
            src_db: "d1".into(),
            src_tb: "t1".into(),
            target_node: Some("node-2".into()),
            target_cluster: "c2".into(),
            target_db: "d2".into(),
            target_tb: "t2".into(),
            webhook_url: None,
        });
    }

    let reloaded = OrchestratorUnit::load_or_init("node-1", path);
    let st = reloaded.status();
    assert_eq!(st.peers_count, 1);
    assert_eq!(st.routes_count, 1);
    assert_eq!(st.sync_rules_count, 1);
    assert_eq!(reloaded.resolve_peer("shop").unwrap().node_id, "node-2");
}
