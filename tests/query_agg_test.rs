use dbfly::cluster::query::aggregate::{AggOp, AggregateSpec};
use dbfly::cluster::query::types::FilterLogic;
use dbfly::cluster::ClusterManager;
use dbfly::storage::{FieldValue, StorageEngine};
use tempfile::tempdir;

#[test]
fn test_query_aggregate_sum_avg_and_group_by() {
    let dir = tempdir().unwrap();
    let engine = StorageEngine::open(dir.path()).unwrap();
    let mut mgr = ClusterManager::new(engine);
    mgr.create_cluster("shop", 100).unwrap();

    let items = [
        (1, "tech", 100),
        (2, "tech", 300),
        (3, "book", 50),
    ];
    for (id, cat, price) in items {
        mgr.add_field("shop", "sales", "orders", id, "root", "cat", FieldValue::Text(cat.into())).unwrap();
        mgr.add_field("shop", "sales", "orders", id, "root", "price", FieldValue::Int(price)).unwrap();
    }

    let avg_all = mgr.query_aggregate("shop", "sales", "orders", "root", &AggregateSpec {
        where_clauses: vec![],
        logic: FilterLogic::And,
        op: AggOp::Avg,
        col: Some("price".into()),
        group_by: None,
    }).unwrap();
    assert_eq!(avg_all["value"], 150.0);

    let sum_by_cat = mgr.query_aggregate("shop", "sales", "orders", "root", &AggregateSpec {
        where_clauses: vec![],
        logic: FilterLogic::And,
        op: AggOp::Sum,
        col: Some("price".into()),
        group_by: Some("cat".into()),
    }).unwrap();
    assert_eq!(sum_by_cat["tech"], 400.0);
    assert_eq!(sum_by_cat["book"], 50.0);
}
