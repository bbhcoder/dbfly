use dbfly::cluster::query::types::{FilterCond, FilterLogic, FilterOp, QuerySpec};
use dbfly::cluster::ClusterManager;
use dbfly::storage::{FieldValue, StorageEngine};
use tempfile::tempdir;

#[test]
fn test_query_or_logic_and_order_by() {
    let dir = tempdir().unwrap();
    let engine = StorageEngine::open(dir.path()).unwrap();
    let mut mgr = ClusterManager::new(engine);
    mgr.create_cluster("c1", 100).unwrap();

    let rows = [
        (1, "Ali", 20),
        (2, "Sara", 35),
        (3, "Reza", 50),
    ];
    for (id, name, age) in rows {
        mgr.add_field("c1", "d1", "users", id, "root", "name", FieldValue::Text(name.into())).unwrap();
        mgr.add_field("c1", "d1", "users", id, "root", "age", FieldValue::Int(age)).unwrap();
    }

    let spec_or = QuerySpec {
        where_clauses: vec![
            FilterCond { col: "age".into(), op: FilterOp::Lt, val: FieldValue::Int(25) },
            FilterCond { col: "age".into(), op: FilterOp::Gt, val: FieldValue::Int(45) },
        ],
        logic: FilterLogic::Or,
        sort_by: Some("age".into()),
        desc: true,
        ..Default::default()
    };

    let res = mgr.query_select("c1", "d1", "users", "root", &spec_or).unwrap();
    assert_eq!(res.len(), 2);
    assert_eq!(res[0].row_id, 3);
    assert_eq!(res[1].row_id, 1);
}
