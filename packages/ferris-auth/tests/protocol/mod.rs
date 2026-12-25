#![allow(dead_code)]
use axum::{
    Router,
    body::{Body, to_bytes},
    http::Request,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use ferris_auth::{Builder, Config, adapters::SeaOrmAdapter, plugins::*, provider::*};
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;
mod grant;
mod http;
pub use grant::*;
pub use http::*;

pub const CLIENT: &str = "fixture-client";
pub const REDIRECT: &str = "https://client.example.test/callback";
pub const PASSWORD: &str = "fixture passphrase only";
pub fn origin() -> String {
    let s = std::env::var("MCP_FIXTURE_ORIGIN")
        .unwrap_or_else(|_| "https://issuer.example.test".into());
    assert!(s.starts_with("https://") && s.ends_with(".example.test"));
    s
}
pub fn service() -> Service {
    bare()
        .with_tool(Tool {
            name: "example.summary",
            description: "Summary",
            run: |_, _| Box::pin(async { Some(json!({"count":1})) }),
        })
        .unwrap()
}
pub fn bare() -> Service {
    let mut seed = [0; 32];
    getrandom::fill(&mut seed).unwrap();
    Service::new(&origin(), &uuid::Uuid::now_v7().to_string(), &seed)
        .unwrap()
        .client(
            CLIENT,
            REDIRECT,
            &format!("{}/mcp", origin()),
            "mcp:read",
            |a| a.home && a.role == "owner",
        )
        .unwrap()
        .organization_claim("org_id")
        .unwrap()
        .targeted_revocation()
}
pub fn config() -> Config {
    Config {
        origin: origin(),
        turnstile: None,
        factor_keyring: Some(
            json!({"active":"test","keys":[{"id":"test","key":B64.encode([3;32])}]})
                .to_string()
                .into(),
        ),
    }
}
pub fn builder(service: Service) -> Builder {
    profile(service, true)
}
fn profile(service: Service, mcp_enabled: bool) -> Builder {
    let mut b = Builder::default().adapter(SeaOrmAdapter);
    for p in [
        username(),
        admin(),
        organization(true),
        last_login_method(),
        two_factor(),
        passkey(),
        api_key(vec![KeyConfig::User, KeyConfig::Organization]),
        jwt(),
        if mcp_enabled { mcp() } else { oauth_provider() },
    ] {
        b = b.plugin(p).unwrap()
    }
    b.provider(service).unwrap()
}

pub async fn local() -> (tempfile::TempDir, libsql::Connection, Router) {
    with_service(service()).await
}

pub async fn with_service(service: Service) -> (tempfile::TempDir, libsql::Connection, Router) {
    fixture(service, true).await
}
pub async fn fixture(
    service: Service,
    mcp_enabled: bool,
) -> (tempfile::TempDir, libsql::Connection, Router) {
    let dir = tempfile::tempdir().unwrap();
    let db = Arc::new(
        libsql::Builder::new_local(dir.path().join("test.db"))
            .build()
            .await
            .unwrap(),
    );

    let app = profile(service.clone(), mcp_enabled)
        .build_native_sqlite(db.clone(), config())
        .await
        .unwrap();
    let c = db.connect().unwrap();
    service.provision(&c).await.unwrap();
    ferris_auth::bootstrap_with(
        SeaOrmAdapter,
        &db,
        "sample",
        "sample@example.test",
        PASSWORD,
    )
    .await
    .unwrap();
    (dir, c, app)
}
