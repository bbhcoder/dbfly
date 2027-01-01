use dbfly::cluster::query::join::{JoinKind, JoinSide, JoinSpec};
use dbfly::cluster::query::types::FilterLogic;
use dbfly::cluster::ClusterManager;
use dbfly::storage::{FieldValue, StorageEngine};
use tempfile::tempdir;

#[test]
fn test_query_inner_and_left_join_across_dbs() {
    let dir = tempdir().unwrap();
    let engine = StorageEngine::open(dir.path()).unwrap();
    let mut mgr = ClusterManager::new(engine);
    mgr.create_cluster("shop", 100).unwrap();

    mgr.add_field("shop", "auth", "users", 1, "root", "uid", FieldValue::Int(10)).unwrap();
    mgr.add_field("shop", "auth", "users", 1, "root", "name", FieldValue::Text("Ali".into())).unwrap();
    mgr.add_field("shop", "auth", "users", 2, "root", "uid", FieldValue::Int(20)).unwrap();
    mgr.add_field("shop", "auth", "users", 2, "root", "name", FieldValue::Text("Sara".into())).unwrap();

    mgr.add_field("shop", "sales", "orders", 100, "root", "user_id", FieldValue::Int(10)).unwrap();
    mgr.add_field("shop", "sales", "orders", 100, "root", "total", FieldValue::Int(500)).unwrap();

    let inner = mgr.query_join("shop", "root", &JoinSpec {
        left: JoinSide { db: "auth".into(), tb: "users".into(), on: "uid".into(), where_clauses: vec![], logic: FilterLogic::And },
        right: JoinSide { db: "sales".into(), tb: "orders".into(), on: "user_id".into(), where_clauses: vec![], logic: FilterLogic::And },
        kind: JoinKind::Inner,
        limit: None,
    }).unwrap();
    assert_eq!(inner.len(), 1);
    assert_eq!(inner[0]["left"]["name"]["Text"], "Ali");
    assert_eq!(inner[0]["right"]["total"]["Int"], 500);

    let left = mgr.query_join("shop", "root", &JoinSpec {
        left: JoinSide { db: "auth".into(), tb: "users".into(), on: "uid".into(), where_clauses: vec![], logic: FilterLogic::And },
        right: JoinSide { db: "sales".into(), tb: "orders".into(), on: "user_id".into(), where_clauses: vec![], logic: FilterLogic::And },
        kind: JoinKind::Left,
        limit: None,
    }).unwrap();
    assert_eq!(left.len(), 2);
}
