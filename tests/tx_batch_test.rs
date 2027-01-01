use dbfly::storage::{FieldValue, StorageBatchOp, StorageEngine};
use std::collections::BTreeMap;
use tempfile::tempdir;

#[test]
fn test_storage_atomic_write_batch() {
    let dir = tempdir().unwrap();
    let engine = StorageEngine::open(dir.path()).unwrap();

    let mut r1 = BTreeMap::new();
    r1.insert(1, FieldValue::Int(100));
    let mut r2 = BTreeMap::new();
    r2.insert(1, FieldValue::Int(250));

    let count = engine.write_batch("c1", &[
        StorageBatchOp::Put { table_id: 1, row_id: 1, fields: r1 },
        StorageBatchOp::Put { table_id: 1, row_id: 2, fields: r2 },
    ]).unwrap();
    assert_eq!(count, 2);

    assert_eq!(engine.get_row("c1", 1, 1).unwrap().unwrap().get(&1), Some(&FieldValue::Int(100)));
    assert_eq!(engine.scan_column("c1", 1, 1).unwrap().len(), 2);

    engine.write_batch("c1", &[
        StorageBatchOp::Delete { table_id: 1, row_id: 1 },
    ]).unwrap();
    assert!(engine.get_row("c1", 1, 1).unwrap().is_none());
    assert_eq!(engine.scan_column("c1", 1, 1).unwrap().len(), 1);
}
