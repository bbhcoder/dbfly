use dbfly::binding::ColumnType;
use dbfly::cluster::{ClusterManager, ClusterStatus};
use dbfly::storage::{FieldValue, StorageEngine};
use std::collections::HashMap;
use tempfile::tempdir;

#[test]
fn test_restart_persistence_and_stale_column_cleanup() {
    let dir = tempdir().unwrap();

    {
        let engine = StorageEngine::open(dir.path()).unwrap();
        let mut mgr = ClusterManager::new(engine);
        mgr.create_cluster("persist_c1", 200).unwrap();

        let reg = mgr.registry_mut("persist_c1").unwrap();
        reg.create_table(1, "users");
        reg.add_column(1, "name", ColumnType::Text).unwrap();
        reg.add_column(1, "nick", ColumnType::Text).unwrap();
        mgr.persist_cluster("persist_c1").unwrap();

        let mut r1 = HashMap::new();
        r1.insert("name".into(), FieldValue::Text("Arsalan".into()));
        r1.insert("nick".into(), FieldValue::Text("dev".into()));
        mgr.put_row("persist_c1", 1, 1, "admin", &r1).unwrap();

        let mut r1_updated = HashMap::new();
        r1_updated.insert("name".into(), FieldValue::Text("Arsalan".into()));
        mgr.put_row("persist_c1", 1, 1, "admin", &r1_updated).unwrap();

        mgr.idle_cluster("persist_c1").unwrap();
    }

    let engine = StorageEngine::open(dir.path()).unwrap();
    let mut mgr = ClusterManager::new(engine);

    assert_eq!(mgr.cluster_status("persist_c1").unwrap(), ClusterStatus::Idle);

    let row = mgr.get_row("persist_c1", 1, 1, "admin").unwrap().unwrap();
    assert_eq!(row.get("name"), Some(&FieldValue::Text("Arsalan".into())));
    assert!(!row.contains_key("nick"));

    let nick_col = mgr.scan_column("persist_c1", 1, "nick", "admin").unwrap();
    assert!(nick_col.is_empty());
}
