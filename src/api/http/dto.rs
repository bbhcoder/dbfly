use crate::api::ws::WsHub;
use crate::auth::AuthManager;
use crate::binding::ColumnType;
use crate::cluster::{ClusterError, ClusterManager};
use crate::edge::{EdgeSandbox, OperationUnit, OrchestratorUnit};
use crate::storage::{FieldId, FieldValue, RowId, TableId};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub type ApiResult<T> = Result<Json<T>, (StatusCode, Json<Value>)>;

#[derive(Clone)]
pub struct AppState {
    pub manager: Arc<Mutex<ClusterManager>>,
    pub auth: Arc<Mutex<AuthManager>>,
    pub hub: WsHub,
    pub orchestrator: OrchestratorUnit,
    pub operation: OperationUnit,
    pub sandbox: EdgeSandbox,
}

impl AppState {
    pub fn new(manager: Arc<Mutex<ClusterManager>>, auth: Arc<Mutex<AuthManager>>, hub: WsHub, node_id: &str) -> Self {
        Self::with_orchestrator(manager, auth, hub, OrchestratorUnit::new(node_id))
    }

    pub fn with_orchestrator(
        manager: Arc<Mutex<ClusterManager>>,
        auth: Arc<Mutex<AuthManager>>,
        hub: WsHub,
        orchestrator: OrchestratorUnit,
    ) -> Self {
        let operation = OperationUnit::new(orchestrator.clone());
        Self { manager, auth, hub, orchestrator, operation, sandbox: EdgeSandbox::new() }
    }
}

#[derive(Serialize)]
pub struct OkRes { pub ok: bool }

#[derive(Deserialize)]
pub struct CreateClusterBody {
    pub cluster_id: String,
    #[serde(default = "default_cap")]
    pub cache_capacity: u64,
}

fn default_cap() -> u64 { 10_000 }

#[derive(Deserialize)]
pub struct StateBody { pub state: String }

#[derive(Deserialize)]
pub struct CreateTableBody { pub table_id: TableId, pub table_name: String }

#[derive(Deserialize)]
pub struct AddColumnBody { pub name: String, pub col_type: String }

#[derive(Deserialize)]
pub struct PreDeployBody { pub change_kind: String, pub field_id: FieldId, pub target_value: String }

#[derive(Deserialize)]
pub struct PutRowBody { pub row_id: RowId, pub role: String, pub fields: HashMap<String, FieldValue> }

#[derive(Deserialize)]
pub struct RoleQuery { pub role: String }

pub fn err_res(code: StatusCode, msg: impl ToString) -> (StatusCode, Json<Value>) {
    (code, Json(json!({ "error": msg.to_string() })))
}

pub fn map_err(e: ClusterError) -> (StatusCode, Json<Value>) {
    let code = match e {
        ClusterError::NotFound(_) => StatusCode::NOT_FOUND,
        ClusterError::Disabled(_) => StatusCode::FORBIDDEN,
        _ => StatusCode::BAD_REQUEST,
    };
    err_res(code, e)
}

pub fn parse_type(s: &str) -> Result<ColumnType, (StatusCode, Json<Value>)> {
    match s.to_lowercase().as_str() {
        "int" => Ok(ColumnType::Int),
        "float" => Ok(ColumnType::Float),
        "text" | "string" => Ok(ColumnType::Text),
        "bool" | "boolean" => Ok(ColumnType::Bool),
        "bytes" => Ok(ColumnType::Bytes),
        _ => Err(err_res(StatusCode::BAD_REQUEST, "invalid col_type")),
    }
}
