use crate::api::cmd::types::{cmd_err, map_auth, req_str, CmdErr, CmdResult};
use crate::api::http::dto::{map_err, AppState};
use crate::auth::Permission;
use crate::cluster::field_ops::table_id_for;
use crate::cluster::query::types::QuerySpec;
use axum::http::StatusCode;
use serde_json::{json, Value};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

fn utc_now_string() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    let (h, m, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let yr = if mo <= 2 { y + 1 } else { y };
    format!("{yr:04}-{mo:02}-{d:02}T{h:02}:{m:02}:{s:02}Z")
}

fn write_log_file(path: &str, action: &str, data: &Value, ts: &str) -> Result<(), CmdErr> {
    if let Some(parent) = Path::new(path).parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| cmd_err(StatusCode::BAD_REQUEST, e))?;
        }
    }
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| cmd_err(StatusCode::BAD_REQUEST, e))?;
    let pretty = serde_json::to_string_pretty(data).unwrap_or_default();
    writeln!(f, "[{ts}] [logs.{action}]\n{pretty}\n--------------------------------------------------")
        .map_err(|e| cmd_err(StatusCode::INTERNAL_SERVER_ERROR, e))
}

pub fn handle_logs(state: &AppState, token: &str, action: &str, p: &Value) -> CmdResult {
    let cid = req_str(p, "cluster")?;
    let db = p.get("db").and_then(|v| v.as_str());
    let tb = p.get("tb").and_then(|v| v.as_str());
    let role = state.auth.lock().unwrap().authorize(token, cid, db, tb, Permission::Read).map_err(map_auth)?;
    let mut mgr = state.manager.lock().unwrap();
    let act = action.to_lowercase();

    let mut out = match act.as_str() {
        "table" => {
            let (d, t) = (req_str(p, "db")?, req_str(p, "tb")?);
            let limit = p.get("limit").and_then(|v| v.as_u64()).map(|n| n as usize);
            let spec = QuerySpec { limit, ..Default::default() };
            let rows = mgr.query_select(cid, d, t, &role, &spec).map_err(map_err)?;
            let info = mgr.table_report(cid, d, t).map_err(map_err)?;
            json!({ "cluster": cid, "db": d, "tb": t, "columns": info.columns, "total_rows": info.row_count, "data": rows })
        }
        "col" => {
            let (d, t, c) = (req_str(p, "db")?, req_str(p, "tb")?, req_str(p, "col")?);
            let entries = mgr.scan_column_named(cid, d, t, c, &role).map_err(map_err)?;
            let arr: Vec<Value> = entries.into_iter().map(|(rid, v)| json!({ "row_id": rid, "val": v })).collect();
            json!({ "cluster": cid, "db": d, "tb": t, "col": c, "count": arr.len(), "values": arr })
        }
        "schema" => {
            if let (Some(d), Some(t)) = (db, tb) {
                let tid = table_id_for(d, t);
                let reg = mgr.registry_mut(cid).map_err(map_err)?;
                let schema = reg.get_table(tid).map_err(|e| cmd_err(StatusCode::NOT_FOUND, e))?;
                serde_json::to_value(schema).unwrap()
            } else {
                let rep = mgr.cluster_report(cid).map_err(map_err)?;
                json!({ "cluster": cid, "dbs": rep.dbs, "tables": rep.tables })
            }
        }
        _ => return Err(cmd_err(StatusCode::BAD_REQUEST, "unknown logs action (use table, col, schema)")),
    };

    if let Some(path) = p.get("out_file").and_then(|v| v.as_str()) {
        let ts = utc_now_string();
        write_log_file(path, &act, &out, &ts)?;
        if let Some(obj) = out.as_object_mut() {
            obj.insert("logged_at".into(), json!(ts));
            obj.insert("logged_to".into(), json!(path));
        }
    }
    Ok(out)
}
