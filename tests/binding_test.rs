use dbfly::binding::{
    decode_column, decode_row, encode_row, BindingError, BindingRegistry, ColumnType,
};
use dbfly::storage::{FieldValue, StorageEngine};
use std::collections::{HashMap, HashSet};
use tempfile::tempdir;

#[test]
fn test_schema_evolution_dynamic_alias_and_acl() {
    let dir = tempdir().unwrap();
    let engine = StorageEngine::open(dir.path()).unwrap();
    let mut reg = BindingRegistry::new();

    reg.create_table(1, "users");
    let f_name = reg.add_column(1, "name", ColumnType::Text).unwrap();
    let f_salary = reg.add_column(1, "salary", ColumnType::Int).unwrap();

    let mut input = HashMap::new();
    input.insert("name".to_string(), FieldValue::Text("Reza".to_string()));
    input.insert("salary".to_string(), FieldValue::Int(5000));

    let raw_row = encode_row(&reg, 1, "admin", &input).unwrap();
    engine.put_row("c1", 1, 1, &raw_row).unwrap();

    reg.change_column_type(1, f_salary, ColumnType::Text).unwrap();
    reg.rotate_alias(1, f_name, Some("col_x99".to_string())).unwrap();
    reg.set_roles(1, f_salary, HashSet::from(["admin".to_string()])).unwrap();

    let stored = engine.get_row("c1", 1, 1).unwrap().unwrap();
    let guest_view = decode_row(&reg, 1, "guest", &stored).unwrap();
    assert_eq!(guest_view.get("col_x99"), Some(&FieldValue::Text("Reza".to_string())));
    assert!(!guest_view.contains_key("salary"));

    let admin_view = decode_row(&reg, 1, "admin", &stored).unwrap();
    assert_eq!(admin_view.get("salary"), Some(&FieldValue::Text("5000".to_string())));

    let raw_col = engine.scan_column("c1", 1, f_salary).unwrap();
    let err = decode_column(&reg, 1, "salary", "guest", &raw_col).unwrap_err();
    assert_eq!(err, BindingError::AccessDenied("salary".to_string()));

    let ok_col = decode_column(&reg, 1, "salary", "admin", &raw_col).unwrap();
    assert_eq!(ok_col, vec![(1, FieldValue::Text("5000".to_string()))]);
}
