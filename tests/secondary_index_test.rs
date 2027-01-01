use dbfly::storage::{FieldValue, StorageEngine};
use std::collections::BTreeMap;
use tempfile::tempdir;

#[test]
fn test_secondary_index_eq_and_range_with_negatives() {
    let dir = tempdir().unwrap();
    let engine = StorageEngine::open(dir.path()).unwrap();

    for (rid, val) in [(1, -50), (2, 0), (3, 100), (4, 100), (5, 250)] {
        let mut row = BTreeMap::new();
        row.insert(1, FieldValue::Int(val));
        engine.put_row("c1", 1, rid, &row).unwrap();
    }

    let indexed = engine.build_index("c1", 1, 1).unwrap();
    assert_eq!(indexed, 5);

    let snap = engine.snapshot("c1").unwrap();
    assert_eq!(snap.index_eq(1, 1, &FieldValue::Int(100)).unwrap(), vec![3, 4]);
    assert_eq!(snap.index_range(1, 1, &FieldValue::Int(100), true, false).unwrap(), vec![5]);
    assert_eq!(snap.index_range(1, 1, &FieldValue::Int(100), true, true).unwrap(), vec![3, 4, 5]);
    assert_eq!(snap.index_range(1, 1, &FieldValue::Int(0), false, true).unwrap(), vec![1, 2]);
    assert_eq!(snap.index_range(1, 1, &FieldValue::Int(0), false, false).unwrap(), vec![1]);
}
