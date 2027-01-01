use crate::api::codec::{parse_col_type, to_status};
use crate::api::pb::{
    Ack, AddColumnReq, AddColumnRes, ClusterStateReq, CreateClusterReq, CreateTableReq,
    PreDeployReq, PreDeployRes,
};
use crate::binding::SchemaChange;
use crate::cluster::ClusterManager;
use std::collections::HashSet;
use tonic::Status;

pub fn handle_create_cluster(mgr: &mut ClusterManager, req: CreateClusterReq) -> Result<Ack, Status> {
    mgr.create_cluster(&req.cluster_id, req.cache_capacity).map_err(to_status)?;
    Ok(Ack { ok: true })
}

pub fn handle_set_state(mgr: &mut ClusterManager, req: ClusterStateReq) -> Result<Ack, Status> {
    match req.state.to_lowercase().as_str() {
        "active" | "enable" => mgr.enable_cluster(&req.cluster_id).map_err(to_status)?,
        "idle" => mgr.idle_cluster(&req.cluster_id).map_err(to_status)?,
        "disabled" | "disable" => mgr.disable_cluster(&req.cluster_id).map_err(to_status)?,
        _ => return Err(Status::invalid_argument("invalid cluster state")),
    }
    Ok(Ack { ok: true })
}

pub fn handle_create_table(mgr: &mut ClusterManager, req: CreateTableReq) -> Result<Ack, Status> {
    let reg = mgr.registry_mut(&req.cluster_id).map_err(to_status)?;
    reg.create_table(req.table_id, &req.table_name);
    mgr.persist_cluster(&req.cluster_id).map_err(to_status)?;
    Ok(Ack { ok: true })
}

pub fn handle_add_column(mgr: &mut ClusterManager, req: AddColumnReq) -> Result<AddColumnRes, Status> {
    let col_type = parse_col_type(&req.col_type)?;
    let reg = mgr.registry_mut(&req.cluster_id).map_err(to_status)?;
    let field_id = reg
        .add_column(req.table_id, &req.name, col_type)
        .map_err(|e| Status::invalid_argument(e.to_string()))?;
    mgr.persist_cluster(&req.cluster_id).map_err(to_status)?;
    Ok(AddColumnRes { field_id })
}

pub fn handle_pre_deploy(mgr: &mut ClusterManager, req: PreDeployReq) -> Result<PreDeployRes, Status> {
    let change = match req.change_kind.to_lowercase().as_str() {
        "type" => SchemaChange::ChangeColumnType {
            field_id: req.field_id,
            new_type: parse_col_type(&req.target_value)?,
        },
        "alias" => SchemaChange::RotateAlias {
            field_id: req.field_id,
            new_alias: Some(req.target_value),
        },
        "roles" => SchemaChange::RestrictRoles {
            field_id: req.field_id,
            roles: req.target_value.split(',').map(|s| s.trim().to_string()).collect::<HashSet<_>>(),
        },
        _ => return Err(Status::invalid_argument("invalid change_kind")),
    };
    let report = mgr
        .pre_deploy_check(&req.cluster_id, req.table_id, &change)
        .map_err(to_status)?;
    Ok(PreDeployRes {
        current_version: report.current_version,
        next_version: report.next_version,
        safe: report.safe,
        scanned_rows: report.scanned_rows as u64,
        failing_row_ids: report.failing_row_ids,
        warnings: report.warnings,
    })
}
