use dbfly::binding::ColumnType;
use dbfly::cluster::{ClusterError, ClusterManager, ClusterStatus};
use dbfly::storage::{FieldValue, StorageEngine};
use std::collections::HashMap;
use tempfile::tempdir;

#[test]
fn test_cluster_lifecycle_idle_wake_and_prewarm() {
    let dir = tempdir().unwrap();
    let engine = StorageEngine::open(dir.path()).unwrap();
    let mut mgr = ClusterManager::new(engine);

    mgr.create_cluster("shop_ir", 1000).unwrap();
    let reg = mgr.registry_mut("shop_ir").unwrap();
    reg.create_table(1, "orders");
    let f_amount = reg.add_column(1, "amount", ColumnType::Int).unwrap();

    let mut row = HashMap::new();
    row.insert("amount".to_string(), FieldValue::Int(450));
    mgr.put_row("shop_ir", 1, 1, "admin", &row).unwrap();
    assert!(mgr.cache_entries("shop_ir").unwrap() >= 1);

    mgr.idle_cluster("shop_ir").unwrap();
    assert_eq!(mgr.cluster_status("shop_ir").unwrap(), ClusterStatus::Idle);
    assert_eq!(mgr.cache_entries("shop_ir").unwrap(), 0);

    let loaded = mgr.prewarm_column("shop_ir", 1, f_amount).unwrap();
    assert_eq!(loaded, 1);
    assert_eq!(mgr.cluster_status("shop_ir").unwrap(), ClusterStatus::Active);

    let col = mgr.scan_column("shop_ir", 1, "amount", "admin").unwrap();
    assert_eq!(col, vec![(1, FieldValue::Int(450))]);

    mgr.disable_cluster("shop_ir").unwrap();
    let err = mgr.get_row("shop_ir", 1, 1, "admin").unwrap_err();
    assert!(matches!(err, ClusterError::Disabled(_)));
}
