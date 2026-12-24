use super::*;
use axum::{
    body::{Body, to_bytes},
    http::Request,
};
use ferris_auth::provider::ResourceAction;
use serde_json::Value;
use tower::ServiceExt;

const BASE: &str = "/api/auth/admin/oauth2/resources";

struct Agent(axum::Router, String);
impl Agent {
    async fn request(&self, method: &str, path: &str, body: Value, code: u16) -> Value {
        let req = Request::builder()
            .method(method)
            .uri(format!("{BASE}{path}"))
            .header("origin", origin())
            .header("cookie", &self.1)
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let r = self.0.clone().oneshot(req).await.unwrap();
        assert_eq!(r.status(), code);
        if !r.status().is_success() {
            return Value::Null;
        }
        serde_json::from_slice(&to_bytes(r.into_body(), 8192).await.unwrap()).unwrap()
    }
}
fn path(name: &str) -> String {
    let url = format!("{}/{name}", origin());
    format!(
        "/{}",
        serde_urlencoded::to_string([("x", url)])
            .unwrap()
            .strip_prefix("x=")
            .unwrap()
    )
}

#[tokio::test]
async fn resource_lifecycle() {
    let svc = service()
        .resource_privileges(|a, _, k| a.home && k.is_none_or(|k| !k.ends_with("/hidden")));
    let (_d, c, app) = with_service(svc).await;
    let agent = Agent(app.clone(), login(&app).await);
    let n = Value::Null;
    let key = format!("{}/reports", origin());
    let p = path("reports");
    let body = json!({"identifier":key,"metadata":{"demo":true},"allowedScopes":["reports:read"]});
    agent
        .request("POST", "", json!({"identifier":"http://example.test"}), 400)
        .await;
    let v = agent.request("POST", "", body.clone(), 201).await;
    assert_eq!(v["identifier"], key);
    assert_eq!(v["allowedScopes"], body["allowedScopes"]);
    assert_eq!(v["policyVersion"], 1);
    agent.request("POST", "", body, 400).await;
    assert_eq!(agent.request("GET", &p, n.clone(), 200).await, v);
    let updated = agent
        .request("PATCH", &p, json!({"name":"Reports"}), 200)
        .await;
    assert_eq!(updated["name"], "Reports");
    assert_eq!(updated["metadata"], v["metadata"]);
    agent
        .request(
            "PATCH",
            &p,
            json!({"dpopBoundAccessTokensRequired":true}),
            400,
        )
        .await;
    assert_eq!(agent.request("GET", &p, n.clone(), 200).await, updated);
    c.execute("UPDATE oauthResource SET identifier='https://issuer.example.test/hidden' WHERE name='Reports'",()).await.unwrap();
    agent.request("GET", &path("hidden"), n.clone(), 401).await;
    assert_eq!(
        agent
            .request("GET", "", n.clone(), 200)
            .await
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let p = path("mcp");
    assert_eq!(
        agent.request("DELETE", &p, n.clone(), 200).await,
        json!({"deleted":true})
    );
    agent.request("GET", &p, n.clone(), 404).await;
    agent.request("DELETE", &p, n, 404).await;
}
#[path = "links.rs"]
mod links;
