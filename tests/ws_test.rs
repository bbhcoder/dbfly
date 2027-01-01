use dbfly::api::{DbEvent, WsHub};
use serde_json::json;

#[tokio::test]
async fn test_hierarchical_ws_hub_broadcast() {
    let hub = WsHub::new();
    let mut sub_cluster = hub.subscribe("c1");
    let mut sub_db = hub.subscribe("c1/shop");
    let mut sub_table = hub.subscribe("c1/shop/orders");
    let mut sub_other = hub.subscribe("c1/shop/users");

    hub.publish(DbEvent::new(
        "c1",
        "shop",
        "orders",
        "row_updated",
        json!({ "row_id": 42 }),
    ));

    assert_eq!(sub_cluster.recv().await.unwrap().table_name, "orders");
    assert_eq!(sub_db.recv().await.unwrap().table_name, "orders");
    assert_eq!(sub_table.recv().await.unwrap().kind, "row_updated");
    assert!(sub_other.try_recv().is_err());
}
