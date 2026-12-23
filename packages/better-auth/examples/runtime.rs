use auth_core::Registry;
use axum::{body::Body, http::Request};
use better_auth::{Builder, Config, plugins::*};
use serde_json::json;
use std::sync::Arc;
use tower::ServiceExt;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let mut b = Builder::default();
    for p in [
        username(),
        admin(),
        organization(true),
        two_factor(),
        passkey(),
        api_key(vec![KeyConfig::User, KeyConfig::Organization]),
        last_login_method(),
    ] {
        b = b.plugin(p).unwrap();
    }
    let mut r = b.plugins().clone();
    assert!(r.teams() && r.key("user") && r.key("organization"));
    assert!(r.register(username()).is_err());
    let mut off = Registry::default();
    off.register(organization(false)).unwrap();
    off.register(api_key(vec![KeyConfig::User])).unwrap();
    assert!(!off.teams() && !off.key("organization"));
    let mut unsupported = vec![];
    for p in [phone_number(), jwt(), mcp()] {
        let id = p.id();
        assert_eq!(
            r.register(p).unwrap_err().kind(),
            std::io::ErrorKind::Unsupported
        );
        assert!(!r.has(id));
        unsupported.push(id);
    }
    let tmp = tempfile::tempdir().unwrap();
    let db = Arc::new(
        libsql::Builder::new_local(tmp.path().join("db"))
            .build()
            .await
            .unwrap(),
    );
    let origin = "https://console.example.test";
    let ring = json!({"active":"fixture","keys":[{"id":"fixture","key":"AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE"}]});
    let app = b
        .build(
            db.clone(),
            Config {
                origin: origin.into(),
                factor_keyring: Some(ring.to_string().into()),
                turnstile: None,
            },
        )
        .await
        .unwrap();
    let c = db.connect().unwrap();
    let mut rows=c.query("SELECT t.name||'.'||p.name FROM sqlite_schema t,pragma_table_info(t.name) p WHERE t.type='table' ORDER BY 1",()).await.unwrap();
    let mut fields = vec![];
    while let Some(row) = rows.next().await.unwrap() {
        fields.push(row.get::<String>(0).unwrap());
    }
    let mut statuses = std::collections::BTreeMap::new();
    for item in std::env::args().skip(1) {
        let (method, path) = item.split_once(' ').unwrap();
        let req = Request::builder()
            .method(method)
            .uri(format!("/api/auth{path}"))
            .header("origin", origin)
            .header("content-type", "application/json")
            .body(Body::from("{}"))
            .unwrap();
        let res = app.clone().oneshot(req).await.unwrap();
        statuses.insert(item, res.status().as_u16());
    }
    println!(
        "{}",
        json!({"registry":r.ids().collect::<Vec<_>>(),"unsupported":unsupported,
        "statuses":statuses,"fields":fields,"runtimeToggles":true})
    );
}
