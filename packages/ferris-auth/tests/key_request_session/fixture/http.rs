use super::ORIGIN;
use axum::{
    Router,
    body::{Body, to_bytes},
    http::Request,
};
use serde_json::Value;
use tower::ServiceExt;

pub(super) async fn send(
    app: &Router,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    input: Value,
) -> axum::response::Response {
    let mut builder = Request::builder()
        .method(method)
        .uri(format!("/api/auth/{path}"))
        .header("origin", ORIGIN)
        .header("content-type", "application/json");
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    app.clone()
        .oneshot(builder.body(Body::from(input.to_string())).unwrap())
        .await
        .unwrap()
}

pub async fn get(app: &Router, path: &str, headers: &[(&str, &str)]) -> (u16, bool, Value) {
    let res = send(app, "GET", path, headers, Value::Null).await;
    (
        res.status().as_u16(),
        res.headers().contains_key("set-cookie"),
        body(res).await,
    )
}

pub(super) async fn body(response: axum::response::Response) -> Value {
    let bytes = to_bytes(response.into_body(), 8192).await.unwrap();
    serde_json::from_slice(&bytes).unwrap_or(Value::Null)
}
