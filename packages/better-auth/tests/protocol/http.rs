use super::*;
use axum::http::HeaderMap;
pub struct Reply(pub u16, pub HeaderMap, pub String);
impl Reply {
    pub fn check(&self, expected: u16) {
        assert_eq!(self.0, expected);
        assert_eq!(self.1["cache-control"], "no-store");
    }
    pub fn value(&self) -> Value {
        serde_json::from_str(&self.2).unwrap()
    }
}
pub async fn send(
    app: &Router,
    path: &str,
    cookie: &str,
    token: &str,
    body: Option<String>,
) -> Reply {
    let mut req = Request::builder().uri(path);
    if !cookie.is_empty() {
        req = req.header("cookie", cookie).header("origin", origin());
    }
    if !token.is_empty() {
        req = req
            .header("authorization", format!("Bearer {token}"))
            .header("mcp-protocol-version", "2025-11-25");
    }
    if let Some(data) = &body {
        let mime = if data.starts_with('{') {
            "application/json"
        } else {
            "application/x-www-form-urlencoded"
        };
        req = req.method("POST").header("content-type", mime)
    }
    let r = app
        .clone()
        .oneshot(req.body(Body::from(body.unwrap_or_default())).unwrap())
        .await
        .unwrap();
    let (h, b) = r.into_parts();
    Reply(
        h.status.as_u16(),
        h.headers,
        String::from_utf8(to_bytes(b, 32768).await.unwrap().to_vec()).unwrap(),
    )
}
pub async fn login(app: &Router) -> String {
    let data = json!({"username":"sample","password":PASSWORD});
    let r = send(
        app,
        "/api/auth/sign-in/username",
        "initial=1",
        "",
        Some(data.to_string()),
    )
    .await;
    assert_eq!(r.0, 200);
    r.1["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string()
}
pub async fn rpc(app: &Router, token: &str, method: &str, params: Value, status: u16) -> Reply {
    let q = json!({"jsonrpc":"2.0","id":1,"method":method,"params":params});
    let r = send(app, "/mcp", "", token, Some(q.to_string())).await;
    r.check(status);
    r
}
pub async fn call(app: &Router, token: &str, status: u16) {
    let r = rpc(
        app,
        token,
        "tools/call",
        json!({"name":"example.summary","arguments":{}}),
        status,
    )
    .await;
    if status == 200 {
        assert_eq!(r.value()["result"]["structuredContent"]["count"], 1);
    }
}
