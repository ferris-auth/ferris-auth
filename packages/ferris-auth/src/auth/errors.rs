use axum::{
    Json,
    http::StatusCode as S,
    response::{IntoResponse, Response},
};
use serde_json::json;

pub(super) fn unavailable(_: impl std::fmt::Display) -> (S, &'static str) {
    (
        S::SERVICE_UNAVAILABLE,
        "Authentication temporarily unavailable",
    )
}
pub(super) fn error(status: S, code: &str, message: &str) -> Response {
    (status, Json(json!({"message":message,"code":code}))).into_response()
}
pub(super) fn normalize(r: Response, login: bool) -> Response {
    if r.headers()
        .get("content-type")
        .is_some_and(|v| v == "application/json")
    {
        return r;
    }
    let s = r.status();
    let (code, msg) = match s {
        S::UNAUTHORIZED if login => (
            "INVALID_USERNAME_OR_PASSWORD",
            "Invalid username or password",
        ),
        S::UNAUTHORIZED => ("UNAUTHORIZED", "Authentication required"),
        S::TOO_MANY_REQUESTS => ("TOO_MANY_REQUESTS", "Too many requests"),
        S::BAD_REQUEST | S::UNPROCESSABLE_ENTITY => ("VALIDATION_ERROR", "Invalid request"),
        _ if s.is_success() => return r,
        _ => ("REQUEST_FAILED", "Request failed"),
    };
    error(s, code, msg)
}
