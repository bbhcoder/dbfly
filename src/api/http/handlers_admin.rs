use crate::api::http::dto::{
    err_res, map_err, parse_type, AddColumnBody, ApiResult, AppState, CreateClusterBody,
    CreateTableBody, OkRes, PreDeployBody, StateBody,
};
use crate::api::ws::DbEvent;
use crate::binding::{PreDeployReport, SchemaChange};
use crate::storage::TableId;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde_json::{json, Value};
use std::collections::HashSet;

pub async fn create_cluster(State(state): State<AppState>, Json(body): Json<CreateClusterBody>) -> ApiResult<OkRes> {
    let mut mgr = state.manager.lock().unwrap();
    mgr.create_cluster(&body.cluster_id, body.cache_capacity).map_err(map_err)?;
    Ok(Json(OkRes { ok: true }))
}

pub async fn set_state(State(state): State<AppState>, Path(cid): Path<String>, Json(body): Json<StateBody>) -> ApiResult<OkRes> {
    let mut mgr = state.manager.lock().unwrap();
    match body.state.to_lowercase().as_str() {
        "active" | "enable" => mgr.enable_cluster(&cid).map_err(map_err)?,
        "idle" => mgr.idle_cluster(&cid).map_err(map_err)?,
        "disabled" | "disable" => mgr.disable_cluster(&cid).map_err(map_err)?,
        _ => return Err(err_res(StatusCode::BAD_REQUEST, "invalid state")),
    }
    Ok(Json(OkRes { ok: true }))
}

pub async fn create_table(State(state): State<AppState>, Path(cid): Path<String>, Json(body): Json<CreateTableBody>) -> ApiResult<OkRes> {
    let mut mgr = state.manager.lock().unwrap();
    let reg = mgr.registry_mut(&cid).map_err(map_err)?;
    reg.create_table(body.table_id, &body.table_name);
    mgr.persist_cluster(&cid).map_err(map_err)?;
    Ok(Json(OkRes { ok: true }))
}

pub async fn add_column(State(state): State<AppState>, Path((cid, tid)): Path<(String, TableId)>, Json(body): Json<AddColumnBody>) -> ApiResult<Value> {
    let col_type = parse_type(&body.col_type)?;
    let (field_id, table_name, version) = {
        let mut mgr = state.manager.lock().unwrap();
        let reg = mgr.registry_mut(&cid).map_err(map_err)?;
        let fid = reg.add_column(tid, &body.name, col_type).map_err(|e| err_res(StatusCode::BAD_REQUEST, e))?;
        let tbl = reg.get_table(tid).map_err(|e| err_res(StatusCode::BAD_REQUEST, e))?;
        let info = (fid, tbl.table_name.clone(), tbl.schema_version);
        mgr.persist_cluster(&cid).map_err(map_err)?;
        info
    };
    state.hub.publish(DbEvent::new(
        cid,
        "default",
        table_name,
        "schema_changed",
        json!({ "field_id": field_id, "name": body.name, "schema_version": version }),
    ));
    Ok(Json(json!({ "field_id": field_id })))
}

pub async fn pre_deploy_check(State(state): State<AppState>, Path((cid, tid)): Path<(String, TableId)>, Json(body): Json<PreDeployBody>) -> ApiResult<PreDeployReport> {
    let change = match body.change_kind.to_lowercase().as_str() {
        "type" => SchemaChange::ChangeColumnType { field_id: body.field_id, new_type: parse_type(&body.target_value)? },
        "alias" => SchemaChange::RotateAlias { field_id: body.field_id, new_alias: Some(body.target_value) },
        "roles" => SchemaChange::RestrictRoles {
            field_id: body.field_id,
            roles: body.target_value.split(',').map(|s| s.trim().to_string()).collect::<HashSet<_>>(),
        },
        _ => return Err(err_res(StatusCode::BAD_REQUEST, "invalid change_kind")),
    };
    let mut mgr = state.manager.lock().unwrap();
    let report = mgr.pre_deploy_check(&cid, tid, &change).map_err(map_err)?;
    Ok(Json(report))
}
