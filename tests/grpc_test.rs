use dbfly::api::pb::{
    value::Kind, AddColumnReq, ClusterStateReq, CreateClusterReq, CreateTableReq, GetRowReq,
    PreDeployReq, PutRowReq, ScanColumnReq, Value,
};
use dbfly::api::{DbflyClient, DbflyServer, DbflyService};
use dbfly::cluster::ClusterManager;
use dbfly::storage::StorageEngine;
use std::collections::HashMap;
use tempfile::tempdir;
use tokio::net::TcpListener;
use tonic::transport::Server;

#[tokio::test]
async fn test_grpc_end_to_end_and_pre_deploy_check() {
    let dir = tempdir().unwrap();
    let engine = StorageEngine::open(dir.path()).unwrap();
    let service = DbflyService::new(ClusterManager::new(engine));

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let incoming = tokio_stream::wrappers::TcpListenerStream::new(listener);

    tokio::spawn(async move {
        Server::builder()
            .add_service(DbflyServer::new(service))
            .serve_with_incoming(incoming)
            .await
            .unwrap();
    });

    let mut client = DbflyClient::connect(format!("http://{addr}")).await.unwrap();

    client.create_cluster(CreateClusterReq { cluster_id: "c1".into(), cache_capacity: 100 }).await.unwrap();
    client.create_table(CreateTableReq { cluster_id: "c1".into(), table_id: 1, table_name: "items".into() }).await.unwrap();
    let col = client.add_column(AddColumnReq { cluster_id: "c1".into(), table_id: 1, name: "sku".into(), col_type: "text".into() }).await.unwrap().into_inner();

    let mut fields = HashMap::new();
    fields.insert("sku".into(), Value { kind: Some(Kind::TextVal("A-10".into())) });
    client.put_row(PutRowReq { cluster_id: "c1".into(), table_id: 1, row_id: 1, role: "admin".into(), fields }).await.unwrap();

    client.set_cluster_state(ClusterStateReq { cluster_id: "c1".into(), state: "idle".into() }).await.unwrap();

    let row = client.get_row(GetRowReq { cluster_id: "c1".into(), table_id: 1, row_id: 1, role: "admin".into() }).await.unwrap().into_inner();
    assert!(row.found);

    let scan = client.scan_column(ScanColumnReq { cluster_id: "c1".into(), table_id: 1, col_name: "sku".into(), role: "admin".into() }).await.unwrap().into_inner();
    assert_eq!(scan.entries.len(), 1);

    let check = client.pre_deploy_check(PreDeployReq {
        cluster_id: "c1".into(),
        table_id: 1,
        field_id: col.field_id,
        change_kind: "type".into(),
        target_value: "int".into(),
    }).await.unwrap().into_inner();
    assert!(!check.safe);
    assert_eq!(check.failing_row_ids, vec![1]);
}
