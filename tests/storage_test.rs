use dbfly::storage::{FieldValue, RowData, StorageEngine};
use tempfile::tempdir;

#[test]
fn test_multi_cluster_row_and_column_storage() {
    let dir = tempdir().unwrap();
    let engine = StorageEngine::open(dir.path()).unwrap();

    let mut row1 = RowData::new();
    row1.insert(1, FieldValue::Text("Ali".to_string()));
    row1.insert(2, FieldValue::Int(100));

    let mut row2 = RowData::new();
    row2.insert(1, FieldValue::Text("Sara".to_string()));
    row2.insert(2, FieldValue::Int(250));

    engine.put_row("proj_alpha", 1, 10, &row1).unwrap();
    engine.put_row("proj_alpha", 1, 20, &row2).unwrap();
    engine.put_row("proj_beta", 1, 10, &row2).unwrap();
    engine.flush().unwrap();

    let fetched_alpha = engine.get_row("proj_alpha", 1, 10).unwrap().unwrap();
    assert_eq!(fetched_alpha.get(&1), Some(&FieldValue::Text("Ali".to_string())));

    let fetched_beta = engine.get_row("proj_beta", 1, 10).unwrap().unwrap();
    assert_eq!(fetched_beta.get(&1), Some(&FieldValue::Text("Sara".to_string())));

    let col_scores = engine.scan_column("proj_alpha", 1, 2).unwrap();
    assert_eq!(
        col_scores,
        vec![(10, FieldValue::Int(100)), (20, FieldValue::Int(250))]
    );
}
