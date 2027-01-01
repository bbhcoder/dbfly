use dbfly::cluster::{ClusterManager, ClusterStatus};
use dbfly::storage::{FieldValue, StorageEngine};
use std::thread;
use std::time::Duration;
use tempfile::tempdir;

#[test]
fn test_auto_idle_watcher_and_flush() {
    let dir = tempdir().unwrap();
    let engine = StorageEngine::open(dir.path()).unwrap();
    let mut mgr = ClusterManager::new(engine);

    mgr.add_field("c_stale", "db1", "t1", 1, "admin", "v", FieldValue::Int(1)).unwrap();
    mgr.add_field("c_active", "db1", "t1", 1, "admin", "v", FieldValue::Int(2)).unwrap();

    thread::sleep(Duration::from_millis(60));
    let _ = mgr.get_row_named("c_active", "db1", "t1", 1, "admin").unwrap();
    thread::sleep(Duration::from_millis(60));

    let idled = mgr.idle_inactive_clusters(Duration::from_millis(90)).unwrap();
    assert_eq!(idled, vec!["c_stale".to_string()]);
    assert_eq!(mgr.cluster_status("c_stale").unwrap(), ClusterStatus::Idle);
    assert_eq!(mgr.cluster_status("c_active").unwrap(), ClusterStatus::Active);

    mgr.flush().unwrap();
}
