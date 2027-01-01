use crate::api::cmd::types::{cmd_err, map_auth, req_str, CmdResult};
use crate::api::http::dto::{map_err, AppState};
use crate::auth::Permission;
use crate::cluster::query::aggregate::AggregateSpec;
use crate::cluster::query::join::JoinSpec;
use crate::cluster::query::types::{FilterCond, FilterLogic, QuerySpec};
use crate::storage::FieldValue;
use axum::http::StatusCode;
use serde_json::{json, Value};
use std::collections::HashMap;

pub fn handle_query(state: &AppState, token: &str, action: &str, p: &Value) -> CmdResult {
    let cid = req_str(p, "cluster")?;
    let act = action.to_uppercase();

    if act == "JOIN" {
        let spec: JoinSpec = serde_json::from_value(p.clone())
            .map_err(|e| cmd_err(StatusCode::BAD_REQUEST, e))?;
        let auth = state.auth.lock().unwrap();
        let role = auth.authorize(token, cid, Some(&spec.left.db), Some(&spec.left.tb), Permission::Read).map_err(map_auth)?;
        auth.authorize(token, cid, Some(&spec.right.db), Some(&spec.right.tb), Permission::Read).map_err(map_auth)?;
        drop(auth);
        let view = state.manager.lock().unwrap().read_view(cid).map_err(map_err)?;
        let rows = view.query_join(&role, &spec).map_err(map_err)?;
        return Ok(json!({ "count": rows.len(), "rows": rows }));
    }

    let (db, tb) = (req_str(p, "db")?, req_str(p, "tb")?);
    let perm = if matches!(act.as_str(), "SELECT" | "AGGREGATE") { Permission::Read } else { Permission::Write };
    let role = state.auth.lock().unwrap().authorize(token, cid, Some(db), Some(tb), perm).map_err(map_auth)?;

    if act == "AGGREGATE" {
        let spec: AggregateSpec = serde_json::from_value(p.clone())
            .map_err(|e| cmd_err(StatusCode::BAD_REQUEST, e))?;
        let view = state.manager.lock().unwrap().read_view(cid).map_err(map_err)?;
        return view.query_aggregate(db, tb, &role, &spec).map_err(map_err);
    }

    if act == "SELECT" {
        let mut spec: QuerySpec = serde_json::from_value(p.clone()).unwrap_or_default();
        if p.get("order").and_then(|v| v.as_str()) == Some("desc") {
            spec.desc = true;
        }
        let view = state.manager.lock().unwrap().read_view(cid).map_err(map_err)?;
        let rows = view.query_select(db, tb, &role, &spec).map_err(map_err)?;
        return Ok(json!({ "count": rows.len(), "rows": rows }));
    }

    let mut mgr = state.manager.lock().unwrap();
    let logic: FilterLogic = serde_json::from_value(p.get("logic").cloned().unwrap_or(json!("and")))
        .unwrap_or_default();

    match act.as_str() {
        "UPDATE" => {
            let conds: Vec<FilterCond> = serde_json::from_value(p.get("where").cloned().unwrap_or(json!([])))
                .map_err(|e| cmd_err(StatusCode::BAD_REQUEST, e))?;
            let set: HashMap<String, FieldValue> = serde_json::from_value(p.get("set").cloned().unwrap_or(json!({})))
                .map_err(|e| cmd_err(StatusCode::BAD_REQUEST, e))?;
            let updated = mgr.query_update_logic(cid, db, tb, &role, &conds, logic, &set).map_err(map_err)?;
            Ok(json!({ "updated": updated }))
        }
        "DELETE" => {
            let conds: Vec<FilterCond> = serde_json::from_value(p.get("where").cloned().unwrap_or(json!([])))
                .map_err(|e| cmd_err(StatusCode::BAD_REQUEST, e))?;
            let deleted = mgr.query_delete_logic(cid, db, tb, &role, &conds, logic).map_err(map_err)?;
            Ok(json!({ "deleted": deleted }))
        }
        _ => Err(cmd_err(StatusCode::BAD_REQUEST, "unknown query action")),
    }
}
