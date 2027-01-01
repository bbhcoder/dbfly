use dbfly::storage::{FieldValue, StorageBatchOp, StorageEngine};
use std::collections::BTreeMap;
use tempfile::tempdir;

#[test]
fn test_mvcc_snapshot_isolation_reads_committed_version() {
    let dir = tempdir().unwrap();
    let engine = StorageEngine::open(dir.path()).unwrap();

    let mut v1 = BTreeMap::new();
    v1.insert(1, FieldValue::Int(100));
    engine.put_row("bank", 1, 1, &v1).unwrap();

    let snap_before = engine.snapshot("bank").unwrap();

    let mut v2 = BTreeMap::new();
    v2.insert(1, FieldValue::Int(50));
    let mut r2 = BTreeMap::new();
    r2.insert(1, FieldValue::Int(500));
    engine.write_batch("bank", &[
        StorageBatchOp::Put { table_id: 1, row_id: 1, fields: v2 },
        StorageBatchOp::Put { table_id: 1, row_id: 2, fields: r2 },
    ]).unwrap();

    assert_eq!(snap_before.get_row(1, 1).unwrap().unwrap().get(&1), Some(&FieldValue::Int(100)));
    assert!(snap_before.get_row(1, 2).unwrap().is_none());
    assert_eq!(snap_before.scan_column(1, 1).unwrap().len(), 1);

    let snap_after = engine.snapshot("bank").unwrap();
    assert_eq!(snap_after.get_row(1, 1).unwrap().unwrap().get(&1), Some(&FieldValue::Int(50)));
    assert_eq!(snap_after.get_row(1, 2).unwrap().unwrap().get(&1), Some(&FieldValue::Int(500)));
    assert_eq!(snap_after.scan_column(1, 1).unwrap().len(), 2);
}
