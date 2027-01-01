pub mod dispatch_admin;
pub mod dispatch_data;
pub mod dispatch_edge;
pub mod dispatch_index;
pub mod dispatch_logs;
pub mod dispatch_query;
pub mod dispatch_setup;
pub mod dispatch_tx;
pub mod schema;
pub mod types;

use crate::api::cmd::dispatch_admin::{handle_cluster, handle_db_tb, handle_user};
use crate::api::cmd::dispatch_data::{handle_col, handle_field, handle_row};
use crate::api::cmd::dispatch_edge::handle_edge;
use crate::api::cmd::dispatch_index::handle_index;
use crate::api::cmd::dispatch_logs::handle_logs;
use crate::api::cmd::dispatch_query::handle_query;
use crate::api::cmd::dispatch_setup::handle_setup;
use crate::api::cmd::dispatch_tx::handle_tx;
use crate::api::cmd::schema::handle_schema;
use crate::api::cmd::types::{cmd_err, CmdErr, ExecReq, ExecRes};
use crate::api::http::dto::AppState;
use crate::edge::MutationEvent;
use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use serde_json::json;

pub async fn exec_handler(
    State(state): State<AppState>,
    Json(req): Json<ExecReq>,
) -> Result<Json<ExecRes>, CmdErr> {
    if !matches!(req.target.as_str(), "edge" | "setup" | "user") {
        if let Some(cid) = req.payload.get("cluster").and_then(|v| v.as_str()) {
            if state.orchestrator.resolve_peer(cid).is_some() {
                let body = json!({
                    "token": req.token, "target": req.target, "action": req.action, "payload": req.payload
                });
                let forwarded = state.operation.forward_exec(cid, body)
                    .await
                    .map_err(|e| cmd_err(StatusCode::BAD_GATEWAY, e))?;
                return Ok(Json(ExecRes { ok: true, data: forwarded["data"].clone() }));
            }
        }
    }

    let data = match req.target.as_str() {
        "user" => handle_user(&state, &req.token, &req.action, &req.payload)?,
        "cluster" => handle_cluster(&state, &req.token, &req.action, &req.payload)?,
        "db" | "tb" => handle_db_tb(&state, &req.token, &req.target, &req.action, &req.payload)?,
        "row" => handle_row(&state, &req.token, &req.action, &req.payload)?,
        "col" => handle_col(&state, &req.token, &req.action, &req.payload)?,
        "field" => handle_field(&state, &req.token, &req.action, &req.payload)?,
        "schema" => handle_schema(&state, &req.token, &req.action, &req.payload)?,
        "query" => handle_query(&state, &req.token, &req.action, &req.payload)?,
        "logs" => handle_logs(&state, &req.token, &req.action, &req.payload)?,
        "setup" => handle_setup(&state, &req.token, &req.action, &req.payload)?,
        "edge" => handle_edge(&state, &req.token, &req.action, &req.payload)?,
        "tx" => handle_tx(&state, &req.token, &req.action, &req.payload)?,
        "index" => handle_index(&state, &req.token, &req.action, &req.payload)?,
        _ => return Err(cmd_err(StatusCode::BAD_REQUEST, "unknown target")),
    };

    if req.target == "row" && matches!(req.action.as_str(), "create" | "update" | "delete") {
        let hop = req.payload.get("_hop").and_then(|v| v.as_u64()).unwrap_or(0) as u8;
        if let (Some(c), Some(d), Some(t), Some(r)) = (
            req.payload.get("cluster").and_then(|v| v.as_str()),
            req.payload.get("db").and_then(|v| v.as_str()),
            req.payload.get("tb").and_then(|v| v.as_str()),
            req.payload.get("row").and_then(|v| v.as_u64()),
        ) {
            state.operation.emit_mutation(MutationEvent {
                origin_node: state.orchestrator.node_id().into(),
                hop,
                cluster: c.into(),
                db: d.into(),
                tb: t.into(),
                action: req.action.clone(),
                row_id: r,
                fields: req.payload.get("fields").cloned(),
            });
        }
    }

    Ok(Json(ExecRes { ok: true, data }))
}
