use crate::auth::AuthError;
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Deserialize)]
pub struct ExecReq {
    pub token: String,
    pub target: String,
    pub action: String,
    #[serde(default)]
    pub payload: Value,
}

#[derive(Serialize)]
pub struct ExecRes {
    pub ok: bool,
    pub data: Value,
}

pub type CmdErr = (StatusCode, Json<Value>);
pub type CmdResult = Result<Value, CmdErr>;

pub fn cmd_err(code: StatusCode, msg: impl ToString) -> CmdErr {
    (code, Json(json!({ "ok": false, "error": msg.to_string() })))
}

pub fn map_auth(e: AuthError) -> CmdErr {
    let code = match e {
        AuthError::Unauthorized => StatusCode::UNAUTHORIZED,
        AuthError::Forbidden => StatusCode::FORBIDDEN,
        AuthError::UserExists(_) => StatusCode::CONFLICT,
        AuthError::UserNotFound(_) => StatusCode::NOT_FOUND,
        AuthError::InvalidInput(_) => StatusCode::BAD_REQUEST,
    };
    cmd_err(code, e)
}

pub fn req_str<'a>(v: &'a Value, key: &str) -> Result<&'a str, CmdErr> {
    v.get(key)
        .and_then(|x| x.as_str())
        .ok_or_else(|| cmd_err(StatusCode::BAD_REQUEST, format!("missing string field: {key}")))
}

pub fn req_u64(v: &Value, key: &str) -> Result<u64, CmdErr> {
    v.get(key)
        .and_then(|x| x.as_u64())
        .ok_or_else(|| cmd_err(StatusCode::BAD_REQUEST, format!("missing u64 field: {key}")))
}
