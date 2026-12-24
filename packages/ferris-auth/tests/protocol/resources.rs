use super::*;
use axum::body::to_bytes;
use ferris_auth::provider::{ResourceAction, ResourceCommand, Service};
use serde_json::Value;
const BASE: &str = "/api/auth/admin/oauth2/resources";
struct Agent(Service, String, libsql::Connection);
impl Agent {
    async fn request(&self, method: &str, path: &str, body: Value, code: u16) -> Value {
        use ResourceCommand::*;
        let (key, client) = path.split_once("/clients/").unwrap_or((path, ""));
        let request = match (method, key, client) {
            ("GET", "", _) => List,
            ("GET", _, _) => Read(key.into()),
            ("POST", "", _) => Create(body),
            ("PATCH", _, _) => Update(key.into(), body),
            ("DELETE", _, "") => Delete(key.into()),
            ("POST", _, _) => Link(key.into(), client.into()),
            ("DELETE", _, _) => Unlink(key.into(), client.into()),
            _ => unreachable!(),
        };
        let mut h = axum::http::HeaderMap::new();
        h.insert("cookie", self.1.parse().unwrap());
        h.insert("origin", origin().parse().unwrap());
        let r = self.0.manage_resource(&self.2, &h, request).await;
        assert_eq!(r.status(), code);
        let success = r.status().is_success();
        let bytes = to_bytes(r.into_body(), 8192).await.unwrap();
        let value = serde_json::from_slice(&bytes);
        if success {
            value.unwrap()
        } else {
            value.unwrap_or(Value::Null)
        }
    }
}
fn path(name: &str) -> String {
    format!("{}/{name}", origin())
}
#[tokio::test]
async fn resource_lifecycle() {
    let svc = service()
        .resource_privileges(|a, _, k| a.home && k.is_none_or(|k| !k.ends_with("/hidden")));
    let (_d, c, app) = with_service(svc.clone()).await;
    let agent = Agent(svc, login(&app).await, c.clone());
    assert_eq!(send(&app, BASE, &agent.1, "", None).await.0, 404);
    let n = Value::Null;
    let key = format!("{}/reports", origin());
    let p = path("reports");
    let body = json!({"identifier":key,"metadata":{"demo":true},"allowedScopes":["reports:read"]});
    agent
        .request("POST", "", json!({"identifier":"http://example.test"}), 400)
        .await;
    let v = agent.request("POST", "", body.clone(), 200).await;
    assert_eq!(v["identifier"], key);
    assert_eq!(v["allowedScopes"], body["allowedScopes"]);
    assert_eq!(v["policyVersion"], 1);
    assert_eq!(
        agent.request("POST", "", body, 400).await,
        json!({"error":"invalid_request","error_description":format!("resource {key} already exists")})
    );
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

#[path = "resources/listing.rs"]
mod listing;
