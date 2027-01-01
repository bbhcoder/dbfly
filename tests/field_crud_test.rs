use dbfly::binding::ColumnType;
use dbfly::cluster::ClusterManager;
use dbfly::storage::{FieldValue, StorageEngine};
use tempfile::tempdir;

#[test]
fn test_field_centric_crud_and_migration() {
    let dir = tempdir().unwrap();
    let engine = StorageEngine::open(dir.path()).unwrap();
    let mut mgr = ClusterManager::new(engine);

    mgr.add_field("c_auto", "sales", "orders", 1, "admin", "price", FieldValue::Int(100)).unwrap();
    mgr.add_field("c_auto", "sales", "orders", 1, "admin", "tag", FieldValue::Text("new".into())).unwrap();
    mgr.up_field("c_auto", "sales", "orders", 1, "admin", "price", FieldValue::Int(250)).unwrap();

    let row = mgr.get_row_named("c_auto", "sales", "orders", 1, "admin").unwrap().unwrap();
    assert_eq!(row.get("price"), Some(&FieldValue::Int(250)));
    assert_eq!(row.get("tag"), Some(&FieldValue::Text("new".into())));

    let migrated = mgr.migrate_field("c_auto", "sales", "orders", "admin", "price", "amount_str", ColumnType::Text).unwrap();
    assert_eq!(migrated, 1);

    let after_mig = mgr.get_row_named("c_auto", "sales", "orders", 1, "admin").unwrap().unwrap();
    assert_eq!(after_mig.get("amount_str"), Some(&FieldValue::Text("250".into())));
    assert!(!after_mig.contains_key("price"));

    assert!(mgr.del_field("c_auto", "sales", "orders", 1, "admin", "tag").unwrap());
    let col_tag = mgr.scan_column_named("c_auto", "sales", "orders", "tag", "admin").unwrap();
    assert!(col_tag.is_empty());
}
