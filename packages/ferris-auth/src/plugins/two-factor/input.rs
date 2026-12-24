use super::*;
use crate::auth::errors::error;
use axum::response::{ErrorResponse, Result};

pub(super) fn reject(code: &str, message: &str) -> ErrorResponse {
    error(Code::BAD_REQUEST, code, message).into()
}

fn invalid(body: &Value, key: &str, expected: &str) -> ErrorResponse {
    let got = match body.get(key) {
        None => "undefined",
        Some(Value::Null) => "null",
        Some(Value::Number(_)) => "number",
        Some(Value::Array(_)) => "array",
        Some(Value::String(_)) => "string",
        Some(Value::Bool(_)) => "boolean",
        _ => "object",
    };
    reject(
        "VALIDATION_ERROR",
        &format!("[body.{key}] Invalid input: expected {expected}, received {got}"),
    )
}

pub(super) fn string<'a>(body: &'a Value, key: &str) -> Result<&'a str> {
    body[key]
        .as_str()
        .ok_or_else(|| invalid(body, key, "string"))
}

pub(super) fn flag(body: &Value, key: &str) -> Result<bool> {
    match body.get(key) {
        None => Ok(false),
        Some(Value::Bool(v)) => Ok(*v),
        _ => Err(invalid(body, key, "boolean")),
    }
}

pub(super) fn no_totp() -> ErrorResponse {
    reject("TOTP_NOT_ENABLED", "TOTP not enabled")
}

pub(super) async fn authorize(
    a: &Auth,
    h: &HeaderMap,
    password: &str,
) -> Result<(crate::storage::Transaction, SessionResponse)> {
    match access::checked(a, h, password.into()).await {
        Err((Code::BAD_REQUEST, _)) => Err(reject("INVALID_PASSWORD", "Invalid password")),
        Err((Code::UNAUTHORIZED, _)) => {
            Err(error(Code::UNAUTHORIZED, "UNAUTHORIZED", "Unauthorized").into())
        }
        other => Ok(other?),
    }
}
