use crate::api::handlers_admin::{
    handle_add_column, handle_create_cluster, handle_create_table, handle_pre_deploy,
    handle_set_state,
};
use crate::api::handlers_data::{handle_delete_row, handle_get_row, handle_put_row, handle_scan_column};
use crate::api::pb::dbfly_server::Dbfly;
use crate::api::pb::{
    Ack, AddColumnReq, AddColumnRes, ClusterStateReq, CreateClusterReq, CreateTableReq,
    DeleteRowReq, DeleteRowRes, GetRowReq, GetRowRes, PreDeployReq, PreDeployRes, PutRowReq,
    ScanColumnReq, ScanColumnRes,
};
use crate::cluster::ClusterManager;
use std::sync::{Arc, Mutex};
use tonic::{Request, Response, Status};

pub struct DbflyService {
    manager: Arc<Mutex<ClusterManager>>,
}

impl DbflyService {
    pub fn new(manager: ClusterManager) -> Self {
        Self::from_shared(Arc::new(Mutex::new(manager)))
    }

    pub fn from_shared(manager: Arc<Mutex<ClusterManager>>) -> Self {
        Self { manager }
    }
}

#[tonic::async_trait]
impl Dbfly for DbflyService {
    async fn create_cluster(&self, req: Request<CreateClusterReq>) -> Result<Response<Ack>, Status> {
        let mut mgr = self.manager.lock().unwrap();
        Ok(Response::new(handle_create_cluster(&mut mgr, req.into_inner())?))
    }

    async fn set_cluster_state(&self, req: Request<ClusterStateReq>) -> Result<Response<Ack>, Status> {
        let mut mgr = self.manager.lock().unwrap();
        Ok(Response::new(handle_set_state(&mut mgr, req.into_inner())?))
    }

    async fn create_table(&self, req: Request<CreateTableReq>) -> Result<Response<Ack>, Status> {
        let mut mgr = self.manager.lock().unwrap();
        Ok(Response::new(handle_create_table(&mut mgr, req.into_inner())?))
    }

    async fn add_column(&self, req: Request<AddColumnReq>) -> Result<Response<AddColumnRes>, Status> {
        let mut mgr = self.manager.lock().unwrap();
        Ok(Response::new(handle_add_column(&mut mgr, req.into_inner())?))
    }

    async fn put_row(&self, req: Request<PutRowReq>) -> Result<Response<Ack>, Status> {
        let mut mgr = self.manager.lock().unwrap();
        Ok(Response::new(handle_put_row(&mut mgr, req.into_inner())?))
    }

    async fn delete_row(&self, req: Request<DeleteRowReq>) -> Result<Response<DeleteRowRes>, Status> {
        let mut mgr = self.manager.lock().unwrap();
        Ok(Response::new(handle_delete_row(&mut mgr, req.into_inner())?))
    }

    async fn get_row(&self, req: Request<GetRowReq>) -> Result<Response<GetRowRes>, Status> {
        let mut mgr = self.manager.lock().unwrap();
        Ok(Response::new(handle_get_row(&mut mgr, req.into_inner())?))
    }

    async fn scan_column(&self, req: Request<ScanColumnReq>) -> Result<Response<ScanColumnRes>, Status> {
        let mut mgr = self.manager.lock().unwrap();
        Ok(Response::new(handle_scan_column(&mut mgr, req.into_inner())?))
    }

    async fn pre_deploy_check(&self, req: Request<PreDeployReq>) -> Result<Response<PreDeployRes>, Status> {
        let mut mgr = self.manager.lock().unwrap();
        Ok(Response::new(handle_pre_deploy(&mut mgr, req.into_inner())?))
    }
}
