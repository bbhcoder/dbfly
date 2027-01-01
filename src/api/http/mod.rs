pub mod dto;
pub mod handlers_admin;
pub mod handlers_data;
pub mod handlers_field;

use crate::api::cmd::exec_handler;
use crate::api::ws::handler::{ws_cluster, ws_db, ws_table};
use axum::routing::{get, post};
use axum::Router;
use dto::AppState;

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/v1/exec", post(exec_handler))
        .route("/clusters", post(handlers_admin::create_cluster))
        .route("/clusters/:cid/state", post(handlers_admin::set_state))
        .route("/clusters/:cid/tables", post(handlers_admin::create_table))
        .route("/clusters/:cid/tables/:tid/columns", post(handlers_admin::add_column))
        .route("/clusters/:cid/tables/:tid/rows", post(handlers_data::put_row))
        .route("/clusters/:cid/tables/:tid/rows/:rid", get(handlers_data::get_row).delete(handlers_data::delete_row))
        .route("/clusters/:cid/tables/:tid/columns/:col", get(handlers_data::scan_column))
        .route("/clusters/:cid/tables/:tid/pre-deploy-check", post(handlers_admin::pre_deploy_check))
        .route("/clusters/:cid/dbs/:db/tables/:table/fields", post(handlers_field::mutate_field))
        .route("/clusters/:cid/dbs/:db/tables/:table/rows/:rid", get(handlers_field::get_row_named))
        .route("/clusters/:cid/dbs/:db/tables/:table/columns/:col", get(handlers_field::scan_col_named))
        .route("/ws/:cid", get(ws_cluster))
        .route("/ws/:cid/:db", get(ws_db))
        .route("/ws/:cid/:db/:table", get(ws_table))
        .with_state(state)
}
