use dbfly::cluster::query::aggregate::{AggOp, AggregateSpec};
use dbfly::cluster::query::join::{JoinKind, JoinSide, JoinSpec};
use dbfly::cluster::query::types::{FilterCond, FilterLogic, FilterOp, QuerySpec};
use dbfly::cluster::{ClusterManager, TxOp};
use dbfly::storage::{FieldValue, StorageEngine};
use std::collections::HashMap;
use std::time::Instant;
use tempfile::tempdir;

fn make_row(i: i64) -> HashMap<String, FieldValue> {
    let mut m = HashMap::with_capacity(20);
    m.insert("cat_id".into(), FieldValue::Int(i % 10));
    m.insert("amount".into(), FieldValue::Int((i * 17) % 1000));
    m.insert("score".into(), FieldValue::Float((i % 100) as f64 * 0.5));
    m.insert("active".into(), FieldValue::Bool(i % 2 == 0));
    m.insert("code".into(), FieldValue::Text(format!("ORD-{i}")));
    for c in 6..=20 {
        m.insert(format!("col_{c}"), FieldValue::Int(i + c));
    }
    m
}

fn run_queries(mgr: &mut ClusterManager, tag: &str) {
    let t1 = Instant::now();
    let pt = mgr.query_select("bench", "sales", "orders", "root", &QuerySpec {
        where_clauses: vec![FilterCond { col: "code".into(), op: FilterOp::Eq, val: FieldValue::Text("ORD-7777".into()) }],
        ..Default::default()
    }).unwrap();
    let pt_us = t1.elapsed().as_micros();

    let t2 = Instant::now();
    let rng = mgr.query_select("bench", "sales", "orders", "root", &QuerySpec {
        where_clauses: vec![FilterCond { col: "amount".into(), op: FilterOp::Gte, val: FieldValue::Int(990) }],
        sort_by: Some("amount".into()),
        desc: true,
        limit: Some(50),
        ..Default::default()
    }).unwrap();
    let rng_us = t2.elapsed().as_micros();

    let t3 = Instant::now();
    let joined = mgr.query_join("bench", "root", &JoinSpec {
        left: JoinSide { db: "sales".into(), tb: "orders".into(), on: "cat_id".into(), where_clauses: vec![FilterCond { col: "amount".into(), op: FilterOp::Gte, val: FieldValue::Int(950) }], logic: FilterLogic::And },
        right: JoinSide { db: "meta".into(), tb: "cats".into(), on: "id".into(), where_clauses: vec![], logic: FilterLogic::And },
        kind: JoinKind::Inner,
        limit: Some(200),
    }).unwrap();
    let join_us = t3.elapsed().as_micros();

    println!("[RUST {tag}] Point EQ (code='ORD-7777'): {:.2} ms ({} us, {} row)", pt_us as f64 / 1000.0, pt_us, pt.len());
    println!("[RUST {tag}] Range GTE (amount>=990):   {:.2} ms ({} us, {} rows)", rng_us as f64 / 1000.0, rng_us, rng.len());
    println!("[RUST {tag}] JOIN (orders x cats):      {:.2} ms ({} us, {} rows)", join_us as f64 / 1000.0, join_us, joined.len());
}

fn main() {
    let dir = tempdir().unwrap();
    let engine = StorageEngine::open_with_budget(dir.path(), 256).unwrap();
    let mut mgr = ClusterManager::new(engine);
    mgr.create_cluster("bench", 20_000).unwrap();

    let t0 = Instant::now();
    for b in 0..20 {
        let mut ops = Vec::with_capacity(500);
        for k in 0..500 {
            let id = (b * 500 + k + 1) as u64;
            ops.push(TxOp::Put { db: "sales".into(), tb: "orders".into(), row: id, fields: make_row(id as i64) });
        }
        mgr.exec_tx("bench", "root", &ops).unwrap();
    }
    println!("[RUST] Seed 10k x 20 cols (tx.commit): {} ms", t0.elapsed().as_millis());

    let mut cat_ops = Vec::new();
    for c in 0..10 {
        let mut f = HashMap::new();
        f.insert("id".into(), FieldValue::Int(c));
        f.insert("title".into(), FieldValue::Text(format!("Category-{c}")));
        cat_ops.push(TxOp::Put { db: "meta".into(), tb: "cats".into(), row: (c + 1) as u64, fields: f });
    }
    mgr.exec_tx("bench", "root", &cat_ops).unwrap();

    run_queries(&mut mgr, "NO-IDX");

    let ti = Instant::now();
    mgr.create_index("bench", "sales", "orders", "code", "root").unwrap();
    mgr.create_index("bench", "sales", "orders", "amount", "root").unwrap();
    mgr.create_index("bench", "sales", "orders", "cat_id", "root").unwrap();
    println!("[RUST] Build 3 Secondary Indexes (30k keys): {} ms", ti.elapsed().as_millis());

    run_queries(&mut mgr, "INDEX ");

    let ta = Instant::now();
    let agg = mgr.query_aggregate("bench", "sales", "orders", "root", &AggregateSpec {
        where_clauses: vec![],
        logic: FilterLogic::And,
        op: AggOp::Sum,
        col: Some("amount".into()),
        group_by: Some("cat_id".into()),
    }).unwrap();
    println!("[RUST] AGGREGATE (SUM + group_by 10k): {} ms (groups: {})", ta.elapsed().as_millis(), agg.as_object().unwrap().len());
}
