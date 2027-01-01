use dbfly::binding::{ColumnType, SchemaChange};
use dbfly::cluster::ClusterManager;
use dbfly::storage::{FieldValue, StorageEngine};
use std::collections::HashMap;
use tempfile::tempdir;

#[test]
fn test_schema_version_and_pre_deploy_check() {
    let dir = tempdir().unwrap();
    let engine = StorageEngine::open(dir.path()).unwrap();
    let mut mgr = ClusterManager::new(engine);

    mgr.create_cluster("app_1", 500).unwrap();
    let reg = mgr.registry_mut("app_1").unwrap();
    reg.create_table(1, "products");
    let f_code = reg.add_column(1, "code", ColumnType::Text).unwrap();
    assert_eq!(reg.get_table(1).unwrap().schema_version, 2);

    let mut r1 = HashMap::new();
    r1.insert("code".to_string(), FieldValue::Text("100".to_string()));
    mgr.put_row("app_1", 1, 1, "admin", &r1).unwrap();

    let mut r2 = HashMap::new();
    r2.insert("code".to_string(), FieldValue::Text("ABC".to_string()));
    mgr.put_row("app_1", 1, 2, "admin", &r2).unwrap();

    let risky = SchemaChange::ChangeColumnType {
        field_id: f_code,
        new_type: ColumnType::Int,
    };
    let report = mgr.pre_deploy_check("app_1", 1, &risky).unwrap();
    assert!(!report.safe);
    assert_eq!(report.current_version, 2);
    assert_eq!(report.next_version, 3);
    assert_eq!(report.failing_row_ids, vec![2]);

    let alias_change = SchemaChange::RotateAlias {
        field_id: f_code,
        new_alias: Some("c_v2".to_string()),
    };
    let warn_report = mgr.pre_deploy_check("app_1", 1, &alias_change).unwrap();
    assert!(warn_report.safe);
    assert_eq!(warn_report.warnings.len(), 1);
}
