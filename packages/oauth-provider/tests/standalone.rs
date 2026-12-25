#![cfg(feature = "server")]
use axum::{body::Body, http::Request};
use ferris_auth_oauth_provider::provider::*;
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

struct NoSession;
impl Host for NoSession {
    fn resolve<'a>(&'a self, _: &'a Connection, _: Lookup<'a>) -> Resolved<'a> {
        Box::pin(async { Err(Denied) })
    }
    fn public_key(&self) -> Value {
        json!({"kid":uuid::Uuid::now_v7().to_string(),"kty":"OKP","crv":"Ed25519","alg":"EdDSA",
               "x":"11qYAYKxCrfVS_7TyWl6dUQChMUTpQvS6dJpugEQITo"})
    }
    fn issue(&self, _: &str, _: &Value) -> Option<String> {
        panic!("unexpected signing")
    }
    fn verify(&self, _: &str, _: &str, _: &str, _: &str) -> Option<Value> {
        None
    }
}
const ORIGIN: &str = "https://auth.example.test";
fn service() -> Service {
    Service::new(ORIGIN, Arc::new(NoSession))
        .unwrap()
        .client(
            "public",
            "https://client.example.test/return",
            "https://resource.example.test/",
            "read",
            |_| false,
        )
        .unwrap()
}

#[tokio::test]
async fn standalone_mount() {
    let db = Arc::new(
        libsql::Builder::new_local(":memory:")
            .build()
            .await
            .unwrap(),
    );
    #[cfg(feature = "postgres")]
    let db = Arc::new(auth_core::transport::Database::libsql(db));
    let svc = service();
    assert_eq!(
        svc.oauth_server_config().unwrap()["scopes_supported"],
        json!(["read"])
    );
    assert!(
        svc.clone()
            .attach(db.clone(), "http://insecure.invalid")
            .is_err()
    );
    let c = db.connect().unwrap();
    let server = svc.attach(db, ORIGIN).unwrap();
    let router = server.router();
    assert!(server.authorized(&c, "invalid").await.is_err());
    for (method, path, status) in [
        ("GET", "/.well-known/oauth-authorization-server", 200),
        ("GET", "/api/auth/oauth2/authorize", 400),
        ("POST", "/api/auth/oauth2/token", 400),
        ("POST", "/api/auth/oauth2/consent", 400),
        ("POST", "/api/auth/oauth2/revoke", 400),
        ("GET", "/api/auth/oauth2/get-clients", 404),
        ("POST", "/api/auth/oauth2/introspect", 404),
        ("GET", "/api/auth/jwks", 404),
        ("POST", "/api/auth/verify", 404),
        ("POST", "/mcp", 404),
    ] {
        let req = Request::builder()
            .uri(path)
            .method(method)
            .body(Body::empty())
            .unwrap();
        let r = router.clone().oneshot(req).await.unwrap();
        assert_eq!(r.status(), status);
        if status != 404 {
            assert_eq!(r.headers()["cache-control"], "no-store")
        }
    }
}
