pub mod pb {
    tonic::include_proto!("dbfly");
}

pub mod cmd;
pub mod codec;
pub mod handlers_admin;
pub mod handlers_data;
pub mod http;
pub mod service;
pub mod ws;

pub use http::build_router;
pub use http::dto::AppState;
pub use pb::dbfly_client::DbflyClient;
pub use pb::dbfly_server::DbflyServer;
pub use service::DbflyService;
pub use ws::{DbEvent, WsHub};
