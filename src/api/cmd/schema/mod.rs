pub mod types;

use crate::api::cmd::schema::types::{load_schema_doc, SchemaDoc};
use crate::api::cmd::types::{cmd_err, map_auth, req_str, CmdErr, CmdResult};
use crate::api::http::dto::{map_err, parse_type, AppState};
use crate::api::ws::DbEvent;
use crate::auth::Permission;
use crate::binding::SchemaChange;
use crate::cluster::field_ops::table_id_for;
use crate::cluster::ClusterManager;
use axum::http::StatusCode;
use serde_json::{json, Value};

fn check_doc(mgr: &mut ClusterManager, cid: &str, db: &str, doc: &SchemaDoc) -> Result<(bool, Vec<Value>), CmdErr> {
    let mut issues = Vec::new();
    for tbl in &doc.tables {
        let tid = table_id_for(db, &tbl.name);
        let existing = mgr.registry_mut(cid).ok().and_then(|r| r.get_table(tid).ok().cloned());
        let Some(tb) = existing else { continue };
        if doc.version <= tb.schema_version {
            issues.push(json!({ "table": tbl.name, "reason": "version_conflict", "current": tb.schema_version, "target": doc.version }));
        }
        for col in &tbl.columns {
            let target_t = parse_type(&col.col_type)?;
            if let Some(cur) = tb.columns.values().find(|c| c.logical_name == col.name) {
                if cur.col_type != target_t {
                    let ch = SchemaChange::ChangeColumnType { field_id: cur.field_id, new_type: target_t };
                    let rep = mgr.pre_deploy_check(cid, tid, &ch).map_err(map_err)?;
                    if !rep.safe {
                        issues.push(json!({ "table": tbl.name, "col": col.name, "failing_rows": rep.failing_row_ids }));
                    }
                }
            }
        }
    }
    Ok((issues.is_empty(), issues))
}

fn apply_doc(mgr: &mut ClusterManager, cid: &str, db: &str, doc: &SchemaDoc) -> Result<(), CmdErr> {
    if !mgr.clusters.contains_key(cid) {
        mgr.create_cluster(cid, 1000).map_err(map_err)?;
    }
    for tbl in &doc.tables {
        let tid = table_id_for(db, &tbl.name);
        let reg = mgr.registry_mut(cid).map_err(map_err)?;
        if reg.get_table(tid).is_err() {
            reg.create_table_in_db(tid, db, &tbl.name);
        }
        for col in &tbl.columns {
            let target_t = parse_type(&col.col_type)?;
            let found = reg.get_table(tid).ok().and_then(|t| {
                t.columns.values().find(|c| c.logical_name == col.name).map(|c| (c.field_id, c.col_type.clone()))
            });
            match found {
                None => { reg.add_column(tid, &col.name, target_t).map_err(|e| cmd_err(StatusCode::BAD_REQUEST, e))?; }
                Some((fid, cur_t)) if cur_t != target_t => {
                    reg.change_column_type(tid, fid, target_t).map_err(|e| cmd_err(StatusCode::BAD_REQUEST, e))?;
                }
                _ => {}
            }
        }
    }
    mgr.persist_cluster(cid).map_err(map_err)?;
    Ok(())
}

pub fn handle_schema(state: &AppState, token: &str, action: &str, p: &Value) -> CmdResult {
    let (cid, db) = (req_str(p, "cluster")?, req_str(p, "db")?);
    let perm = if action == "apply" { Permission::Admin } else { Permission::Read };
    state.auth.lock().unwrap().authorize(token, cid, Some(db), None, perm).map_err(map_auth)?;
    let mut mgr = state.manager.lock().unwrap();

    match action {
        "precheck" | "validate" => {
            let doc = load_schema_doc(p, cid, db)?;
            let (safe, issues) = check_doc(&mut mgr, cid, db, &doc)?;
            Ok(json!({ "safe": safe, "target_version": doc.version, "issues": issues }))
        }
        "apply" => {
            let doc = load_schema_doc(p, cid, db)?;
            let (safe, issues) = check_doc(&mut mgr, cid, db, &doc)?;
            if !safe {
                return Err((StatusCode::CONFLICT, axum::Json(json!({ "ok": false, "error": "schema precheck failed", "issues": issues }))));
            }
            apply_doc(&mut mgr, cid, db, &doc)?;
            let out = json!({ "applied": true, "version": doc.version, "tables": doc.tables.len() });
            state.hub.publish(DbEvent::new(cid, db, "*", "schema_applied", out.clone()));
            Ok(out)
        }
        "inspect" | "get" => {
            let tb_name = req_str(p, "tb")?;
            let tid = table_id_for(db, tb_name);
            let reg = mgr.registry_mut(cid).map_err(map_err)?;
            let tb = reg.get_table(tid).map_err(|e| cmd_err(StatusCode::NOT_FOUND, e))?;
            Ok(serde_json::to_value(tb).unwrap())
        }
        _ => Err(cmd_err(StatusCode::BAD_REQUEST, "unknown schema action")),
    }
}
