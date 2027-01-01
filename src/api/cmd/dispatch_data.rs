use crate::api::cmd::types::{cmd_err, map_auth, req_str, req_u64, CmdResult};
use crate::api::http::dto::{map_err, parse_type, AppState};
use crate::api::ws::DbEvent;
use crate::auth::Permission;
use crate::binding::SchemaChange;
use crate::cluster::field_ops::{infer_col_type, table_id_for};
use crate::storage::FieldValue;
use axum::http::StatusCode;
use serde_json::{json, Value};
use std::collections::HashMap;

pub fn handle_row(state: &AppState, token: &str, action: &str, p: &Value) -> CmdResult {
    let (cid, db, tb, rid) = (req_str(p, "cluster")?, req_str(p, "db")?, req_str(p, "tb")?, req_u64(p, "row")?);
    let perm = if action == "get" { Permission::Read } else { Permission::Write };
    let role = state.auth.lock().unwrap().authorize(token, cid, Some(db), Some(tb), perm).map_err(map_auth)?;
    let mut mgr = state.manager.lock().unwrap();
    let tid = table_id_for(db, tb);
    match action {
        "create" | "put" | "update" => {
            let fields: HashMap<String, FieldValue> = serde_json::from_value(
                p.get("fields").cloned().unwrap_or(json!({})),
            ).map_err(|e| cmd_err(StatusCode::BAD_REQUEST, e))?;
            for (k, v) in &fields {
                mgr.ensure_field_ready(cid, db, tb, k, &role, infer_col_type(v)).map_err(map_err)?;
            }
            mgr.put_row(cid, tid, rid, &role, &fields).map_err(map_err)?;
            let out = json!({ "row_id": rid, "fields": fields });
            state.hub.publish(DbEvent::new(cid, db, tb, "row_updated", out.clone()));
            Ok(out)
        }
        "get" => {
            let row = mgr.get_row(cid, tid, rid, &role).map_err(map_err)?;
            Ok(json!({ "found": row.is_some(), "fields": row.unwrap_or_default() }))
        }
        "del" | "delete" => {
            let deleted = mgr.delete_row(cid, tid, rid).map_err(map_err)?;
            if deleted {
                state.hub.publish(DbEvent::new(cid, db, tb, "row_deleted", json!({ "row_id": rid })));
            }
            Ok(json!({ "deleted": deleted }))
        }
        _ => Err(cmd_err(StatusCode::BAD_REQUEST, "unknown row action")),
    }
}

pub fn handle_col(state: &AppState, token: &str, action: &str, p: &Value) -> CmdResult {
    let (cid, db, tb) = (req_str(p, "cluster")?, req_str(p, "db")?, req_str(p, "tb")?);
    let perm = if action == "scan" || action == "precheck" { Permission::Read } else { Permission::Admin };
    let role = state.auth.lock().unwrap().authorize(token, cid, Some(db), Some(tb), perm).map_err(map_auth)?;
    let mut mgr = state.manager.lock().unwrap();
    let tid = table_id_for(db, tb);
    match action {
        "scan" => {
            let col = req_str(p, "col")?;
            let entries = mgr.scan_column(cid, tid, col, &role).map_err(map_err)?;
            Ok(json!({ "entries": entries }))
        }
        "migrate" => {
            let (from, to, t) = (req_str(p, "from")?, req_str(p, "to")?, parse_type(req_str(p, "type")?)?);
            let n = mgr.migrate_field(cid, db, tb, &role, from, to, t).map_err(map_err)?;
            Ok(json!({ "migrated": n }))
        }
        "precheck" => {
            let col = req_str(p, "col")?;
            let fid = mgr.registry_mut(cid).map_err(map_err)?.resolve_column(tid, col, &role).map_err(|e| cmd_err(StatusCode::BAD_REQUEST, e))?.field_id;
            let change = SchemaChange::ChangeColumnType { field_id: fid, new_type: parse_type(req_str(p, "type")?)? };
            let report = mgr.pre_deploy_check(cid, tid, &change).map_err(map_err)?;
            Ok(serde_json::to_value(report).unwrap())
        }
        _ => Err(cmd_err(StatusCode::BAD_REQUEST, "unknown col action")),
    }
}

pub fn handle_field(state: &AppState, token: &str, action: &str, p: &Value) -> CmdResult {
    let (cid, db, tb, rid, col) = (req_str(p, "cluster")?, req_str(p, "db")?, req_str(p, "tb")?, req_u64(p, "row")?, req_str(p, "col")?);
    let perm = if action == "get" { Permission::Read } else { Permission::Write };
    let role = state.auth.lock().unwrap().authorize(token, cid, Some(db), Some(tb), perm).map_err(map_auth)?;
    let mut mgr = state.manager.lock().unwrap();
    match action {
        "add" | "put" | "create" | "up" | "update" => {
            let val: FieldValue = serde_json::from_value(p.get("val").cloned().unwrap_or(Value::Null))
                .map_err(|e| cmd_err(StatusCode::BAD_REQUEST, e))?;
            mgr.add_field(cid, db, tb, rid, &role, col, val.clone()).map_err(map_err)?;
            let out = json!({ "row_id": rid, "col": col, "val": val });
            state.hub.publish(DbEvent::new(cid, db, tb, format!("field_{action}"), out.clone()));
            Ok(out)
        }
        "get" => {
            let row = mgr.get_row_named(cid, db, tb, rid, &role).map_err(map_err)?;
            let val = row.and_then(|mut m| m.remove(col));
            Ok(json!({ "found": val.is_some(), "val": val }))
        }
        "del" | "delete" => {
            let deleted = mgr.del_field(cid, db, tb, rid, &role, col).map_err(map_err)?;
            if deleted {
                state.hub.publish(DbEvent::new(cid, db, tb, "field_del", json!({ "row_id": rid, "col": col })));
            }
            Ok(json!({ "deleted": deleted }))
        }
        _ => Err(cmd_err(StatusCode::BAD_REQUEST, "unknown field action")),
    }
}
