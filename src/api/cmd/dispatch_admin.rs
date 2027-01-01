use crate::api::cmd::types::{cmd_err, map_auth, req_str, CmdResult};
use crate::api::http::dto::{map_err, AppState};
use crate::auth::{Permission, Scope};
use crate::cluster::field_ops::table_id_for;
use axum::http::StatusCode;
use serde_json::{json, Value};

pub fn handle_user(state: &AppState, token: &str, action: &str, p: &Value) -> CmdResult {
    let mgr = state.manager.lock().unwrap();
    let mut auth = state.auth.lock().unwrap();
    let caller = auth.authenticate(token).map_err(map_auth)?;
    if !caller.is_root {
        return Err(cmd_err(StatusCode::FORBIDDEN, "root required"));
    }
    match action {
        "create" => {
            auth.create_user(req_str(p, "username")?, req_str(p, "token")?, &mgr.engine).map_err(map_auth)?;
            Ok(json!({ "created": true }))
        }
        "del" | "delete" => {
            let deleted = auth.delete_user(req_str(p, "username")?, &mgr.engine).map_err(map_auth)?;
            Ok(json!({ "deleted": deleted }))
        }
        "grant" => {
            let scope = Scope::parse(req_str(p, "scope")?).map_err(map_auth)?;
            let perm = Permission::parse(req_str(p, "perm")?).map_err(map_auth)?;
            auth.grant(req_str(p, "username")?, scope, perm, &mgr.engine).map_err(map_auth)?;
            Ok(json!({ "granted": true }))
        }
        "revoke" => {
            let scope = Scope::parse(req_str(p, "scope")?).map_err(map_auth)?;
            auth.revoke(req_str(p, "username")?, &scope, &mgr.engine).map_err(map_auth)?;
            Ok(json!({ "revoked": true }))
        }
        "list" => Ok(json!({ "users": auth.list_users() })),
        "report" => {
            let users = auth.detailed_report();
            Ok(json!({ "user_count": users.len(), "users": users }))
        }
        _ => Err(cmd_err(StatusCode::BAD_REQUEST, "unknown user action")),
    }
}

pub fn handle_cluster(state: &AppState, token: &str, action: &str, p: &Value) -> CmdResult {
    if action == "report" || action == "stats" {
        let auth = state.auth.lock().unwrap();
        let mgr = state.manager.lock().unwrap();
        if let Some(cid) = p.get("cluster").and_then(|v| v.as_str()) {
            auth.authorize(token, cid, None, None, Permission::Read).map_err(map_auth)?;
            return Ok(serde_json::to_value(mgr.cluster_report(cid).map_err(map_err)?).unwrap());
        }
        let caller = auth.authenticate(token).map_err(map_auth)?;
        if !caller.is_root {
            return Err(cmd_err(StatusCode::FORBIDDEN, "root required for global report"));
        }
        return Ok(serde_json::to_value(mgr.global_report().map_err(map_err)?).unwrap());
    }
    let cid = req_str(p, "cluster")?;
    let req_perm = if action == "status" { Permission::Read } else { Permission::Admin };
    state.auth.lock().unwrap().authorize(token, cid, None, None, req_perm).map_err(map_auth)?;
    let mut mgr = state.manager.lock().unwrap();
    match action {
        "create" => {
            let cap = p.get("cache_capacity").and_then(|v| v.as_u64()).unwrap_or(1000);
            mgr.create_cluster(cid, cap).map_err(map_err)?;
            Ok(json!({ "cluster": cid, "status": "Active" }))
        }
        "status" => Ok(json!({ "cluster": cid, "status": format!("{:?}", mgr.cluster_status(cid).map_err(map_err)?) })),
        "idle" => { mgr.idle_cluster(cid).map_err(map_err)?; Ok(json!({ "status": "Idle" })) }
        "active" | "enable" => { mgr.enable_cluster(cid).map_err(map_err)?; Ok(json!({ "status": "Active" })) }
        "disable" | "del" => { mgr.disable_cluster(cid).map_err(map_err)?; Ok(json!({ "status": "Disabled" })) }
        _ => Err(cmd_err(StatusCode::BAD_REQUEST, "unknown cluster action")),
    }
}

pub fn handle_db_tb(state: &AppState, token: &str, target: &str, action: &str, p: &Value) -> CmdResult {
    let (cid, db) = (req_str(p, "cluster")?, req_str(p, "db")?);
    let perm = if action == "info" { Permission::Read } else { Permission::Admin };
    let tb_opt = p.get("tb").and_then(|v| v.as_str());
    state.auth.lock().unwrap().authorize(token, cid, Some(db), tb_opt, perm).map_err(map_auth)?;
    let mut mgr = state.manager.lock().unwrap();
    if action == "info" && target == "tb" {
        let tb = req_str(p, "tb")?;
        return Ok(serde_json::to_value(mgr.table_report(cid, db, tb).map_err(map_err)?).unwrap());
    }
    if !mgr.clusters.contains_key(cid) {
        mgr.create_cluster(cid, 1000).map_err(map_err)?;
    }
    match (target, action) {
        ("db", "create") => Ok(json!({ "cluster": cid, "db": db, "ready": true })),
        ("tb", "create") => {
            let tb = req_str(p, "tb")?;
            let tid = table_id_for(db, tb);
            let reg = mgr.registry_mut(cid).map_err(map_err)?;
            if reg.get_table(tid).is_err() {
                reg.create_table_in_db(tid, db, tb);
                mgr.persist_cluster(cid).map_err(map_err)?;
            }
            Ok(json!({ "cluster": cid, "db": db, "tb": tb, "table_id": tid }))
        }
        _ => Err(cmd_err(StatusCode::BAD_REQUEST, "unknown db/tb action")),
    }
}
