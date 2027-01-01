use crate::api::http::dto::{err_res, map_err, parse_type, ApiResult, AppState, RoleQuery};
use crate::api::ws::DbEvent;
use crate::storage::{FieldValue, RowId};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
pub struct FieldOpBody {
    pub op: String,
    pub role: String,
    pub row_id: Option<RowId>,
    pub col_name: Option<String>,
    pub value: Option<FieldValue>,
    pub from_col: Option<String>,
    pub to_col: Option<String>,
    pub target_type: Option<String>,
}

pub async fn mutate_field(
    State(state): State<AppState>,
    Path((cid, db, table)): Path<(String, String, String)>,
    Json(body): Json<FieldOpBody>,
) -> ApiResult<Value> {
    let mut mgr = state.manager.lock().unwrap();
    let res = match body.op.as_str() {
        "add" | "up" => {
            let rid = body.row_id.ok_or_else(|| err_res(StatusCode::BAD_REQUEST, "row_id required"))?;
            let col = body.col_name.ok_or_else(|| err_res(StatusCode::BAD_REQUEST, "col_name required"))?;
            let val = body.value.ok_or_else(|| err_res(StatusCode::BAD_REQUEST, "value required"))?;
            mgr.add_field(&cid, &db, &table, rid, &body.role, &col, val.clone()).map_err(map_err)?;
            json!({ "ok": true, "op": body.op, "row_id": rid, "col": col, "value": val })
        }
        "del" => {
            let rid = body.row_id.ok_or_else(|| err_res(StatusCode::BAD_REQUEST, "row_id required"))?;
            let col = body.col_name.ok_or_else(|| err_res(StatusCode::BAD_REQUEST, "col_name required"))?;
            let deleted = mgr.del_field(&cid, &db, &table, rid, &body.role, &col).map_err(map_err)?;
            json!({ "ok": true, "deleted": deleted, "row_id": rid, "col": col })
        }
        "migrate" => {
            let from = body.from_col.ok_or_else(|| err_res(StatusCode::BAD_REQUEST, "from_col required"))?;
            let to = body.to_col.ok_or_else(|| err_res(StatusCode::BAD_REQUEST, "to_col required"))?;
            let t = parse_type(body.target_type.as_deref().unwrap_or("text"))?;
            let count = mgr.migrate_field(&cid, &db, &table, &body.role, &from, &to, t).map_err(map_err)?;
            json!({ "ok": true, "migrated": count, "from": from, "to": to })
        }
        _ => return Err(err_res(StatusCode::BAD_REQUEST, "invalid op")),
    };
    drop(mgr);
    state.hub.publish(DbEvent::new(cid, db, table, format!("field_{}", body.op), res.clone()));
    Ok(Json(res))
}

pub async fn get_row_named(
    State(state): State<AppState>,
    Path((cid, db, table, rid)): Path<(String, String, String, RowId)>,
    Query(q): Query<RoleQuery>,
) -> ApiResult<Value> {
    let mut mgr = state.manager.lock().unwrap();
    let row = mgr.get_row_named(&cid, &db, &table, rid, &q.role).map_err(map_err)?;
    Ok(Json(json!({ "found": row.is_some(), "fields": row.unwrap_or_default() })))
}

pub async fn scan_col_named(
    State(state): State<AppState>,
    Path((cid, db, table, col)): Path<(String, String, String, String)>,
    Query(q): Query<RoleQuery>,
) -> ApiResult<Value> {
    let mut mgr = state.manager.lock().unwrap();
    let entries = mgr.scan_column_named(&cid, &db, &table, &col, &q.role).map_err(map_err)?;
    Ok(Json(json!({ "entries": entries })))
}
