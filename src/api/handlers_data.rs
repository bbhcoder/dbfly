use crate::api::codec::{from_proto_val, to_proto_val, to_status};
use crate::api::pb::{
    Ack, ColumnEntry, DeleteRowReq, DeleteRowRes, GetRowReq, GetRowRes, PutRowReq, ScanColumnReq,
    ScanColumnRes,
};
use crate::cluster::ClusterManager;
use std::collections::HashMap;
use tonic::Status;

pub fn handle_put_row(mgr: &mut ClusterManager, req: PutRowReq) -> Result<Ack, Status> {
    let input: HashMap<_, _> = req.fields.into_iter().map(|(k, v)| (k, from_proto_val(v))).collect();
    mgr.put_row(&req.cluster_id, req.table_id, req.row_id, &req.role, &input)
        .map_err(to_status)?;
    Ok(Ack { ok: true })
}

pub fn handle_delete_row(mgr: &mut ClusterManager, req: DeleteRowReq) -> Result<DeleteRowRes, Status> {
    let deleted = mgr
        .delete_row(&req.cluster_id, req.table_id, req.row_id)
        .map_err(to_status)?;
    Ok(DeleteRowRes { deleted })
}

pub fn handle_get_row(mgr: &mut ClusterManager, req: GetRowReq) -> Result<GetRowRes, Status> {
    let row = mgr
        .get_row(&req.cluster_id, req.table_id, req.row_id, &req.role)
        .map_err(to_status)?;
    match row {
        Some(map) => Ok(GetRowRes {
            found: true,
            fields: map.into_iter().map(|(k, v)| (k, to_proto_val(v))).collect(),
        }),
        None => Ok(GetRowRes { found: false, fields: HashMap::new() }),
    }
}

pub fn handle_scan_column(mgr: &mut ClusterManager, req: ScanColumnReq) -> Result<ScanColumnRes, Status> {
    let rows = mgr
        .scan_column(&req.cluster_id, req.table_id, &req.col_name, &req.role)
        .map_err(to_status)?;
    let entries = rows
        .into_iter()
        .map(|(row_id, v)| ColumnEntry { row_id, value: Some(to_proto_val(v)) })
        .collect();
    Ok(ScanColumnRes { entries })
}
