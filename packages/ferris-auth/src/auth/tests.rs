use axum::{
    Router,
    body::{Body, to_bytes},
    extract::Request,
    http::{Method, header},
    response::Response,
};
use serde_json::Value;
use tower::ServiceExt;

const ORIGIN: &str = "https://console.example.test";

pub(in crate::auth) async fn request(
    app: &Router,
    method: Method,
    path: &str,
    cookie: &str,
    body: Option<Value>,
) -> Response {
    scoped_request(app, method, path, cookie, body, None).await
}

pub(in crate::auth) async fn scoped_request(
    app: &Router,
    method: Method,
    path: &str,
    cookie: &str,
    body: Option<Value>,
    session: Option<&str>,
) -> Response {
    let mut builder = Request::builder();
    if let Some(id) = session {
        builder = builder.header("x-session", id);
    }
    let request = builder
        .method(method)
        .uri(path)
        .header(header::ORIGIN, ORIGIN)
        .header(header::COOKIE, cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .body(body.map_or_else(Body::empty, |json| Body::from(json.to_string())))
        .unwrap();
    app.clone().oneshot(request).await.unwrap()
}

pub(in crate::auth) async fn body(response: Response) -> Value {
    let bytes = to_bytes(response.into_body(), 4096).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}
