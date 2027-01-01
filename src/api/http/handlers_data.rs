use crate::api::http::dto::{map_err, ApiResult, AppState, OkRes, PutRowBody, RoleQuery};
use crate::api::ws::DbEvent;
use crate::storage::{RowId, TableId};
use axum::extract::{Path, Query, State};
use axum::Json;
use serde_json::{json, Value};

pub async fn put_row(State(state): State<AppState>, Path((cid, tid)): Path<(String, TableId)>, Json(body): Json<PutRowBody>) -> ApiResult<OkRes> {
    let table_name = {
        let mut mgr = state.manager.lock().unwrap();
        mgr.put_row(&cid, tid, body.row_id, &body.role, &body.fields).map_err(map_err)?;
        mgr.registry_mut(&cid).ok().and_then(|r| r.get_table(tid).ok()).map(|t| t.table_name.clone()).unwrap_or_else(|| tid.to_string())
    };
    state.hub.publish(DbEvent::new(cid, "default", table_name, "row_updated", json!({ "row_id": body.row_id, "fields": body.fields })));
    Ok(Json(OkRes { ok: true }))
}

pub async fn delete_row(State(state): State<AppState>, Path((cid, tid, rid)): Path<(String, TableId, RowId)>) -> ApiResult<Value> {
    let (deleted, table_name) = {
        let mut mgr = state.manager.lock().unwrap();
        let del = mgr.delete_row(&cid, tid, rid).map_err(map_err)?;
        let name = mgr.registry_mut(&cid).ok().and_then(|r| r.get_table(tid).ok()).map(|t| t.table_name.clone()).unwrap_or_else(|| tid.to_string());
        (del, name)
    };
    if deleted {
        state.hub.publish(DbEvent::new(cid, "default", table_name, "row_deleted", json!({ "row_id": rid })));
    }
    Ok(Json(json!({ "deleted": deleted })))
}

pub async fn get_row(State(state): State<AppState>, Path((cid, tid, rid)): Path<(String, TableId, RowId)>, Query(q): Query<RoleQuery>) -> ApiResult<Value> {
    let mut mgr = state.manager.lock().unwrap();
    let row = mgr.get_row(&cid, tid, rid, &q.role).map_err(map_err)?;
    Ok(Json(json!({ "found": row.is_some(), "fields": row.unwrap_or_default() })))
}

pub async fn scan_column(State(state): State<AppState>, Path((cid, tid, col)): Path<(String, TableId, String)>, Query(q): Query<RoleQuery>) -> ApiResult<Value> {
    let mut mgr = state.manager.lock().unwrap();
    let entries = mgr.scan_column(&cid, tid, &col, &q.role).map_err(map_err)?;
    Ok(Json(json!({ "entries": entries })))
}
