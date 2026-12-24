#![cfg(feature = "postgres")]
#[path = "postgres/revoke.rs"]
mod revoke;
use axum::{
    Router,
    body::{Body, to_bytes},
    http::Request,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use ferris_auth::{Builder, Config, Postgres, adapters::SeaOrmAdapter, plugins::*};
use serde_json::{Value, json};
use tower::ServiceExt;
#[path = "postgres/factors.rs"]
mod factors;
#[path = "postgres/plugins.rs"]
mod flow;
const PASSWORD: &str = "example passphrase fixture";
const ORIGIN: &str = "https://console.example.test";

async fn send(app: &Router, c: &str, path: &str, input: Value, status: u16) -> (Value, String) {
    let req = Request::builder()
        .uri(format!("/api/auth/{path}"))
        .method(if input.is_null() { "GET" } else { "POST" })
        .header("Origin", ORIGIN)
        .header("Content-Type", "application/json")
        .header("Cookie", c)
        .body(Body::from(input.to_string()))
        .unwrap();
    let r = app.clone().oneshot(req).await.unwrap();
    assert_eq!(r.status(), status, "{path}");
    let cookie = r
        .headers()
        .get("set-cookie")
        .map(|v| v.to_str().unwrap().split(';').next().unwrap().to_owned())
        .unwrap_or_default();
    let bytes = to_bytes(r.into_body(), 32768).await.unwrap();
    let value = if bytes.is_empty() || status >= 400 {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap()
    };
    (value, cookie)
}
fn config() -> Config {
    let k =
        json!({"active":"fixture","keys":[{"id":"fixture","key":URL_SAFE_NO_PAD.encode([1;32])}]});
    Config {
        origin: ORIGIN.into(),
        factor_keyring: Some(k.to_string().into()),
        turnstile: None,
    }
}
fn profile(teams: bool) -> Builder {
    let mut b = Builder::default();
    for p in [
        username(),
        admin(),
        flow::lifecycle::registration(teams),
        api_key(vec![KeyConfig::Organization, KeyConfig::User]),
        two_factor(),
        passkey(),
    ] {
        b = b.plugin(p).unwrap();
    }
    b
}
#[tokio::test]
#[ignore = "requires a fresh disposable database named auth_fixture on TEST_PG"]
async fn postgres_router() {
    let dir = std::env::var("TEST_PG").unwrap();
    assert!(
        dir.starts_with('/')
            && dir
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"/._-".contains(&b))
    );
    let db = Postgres::connect(
        &format!("postgres://postgres@localhost/auth_fixture?host={dir}&sslmode=disable"),
        3,
    )
    .await
    .unwrap();
    assert!(profile(true).build_postgres(&db, config()).await.is_err());
    let build = |teams| {
        profile(teams)
            .adapter(SeaOrmAdapter)
            .build_postgres(&db, config())
    };
    let _ = build(true).await.unwrap();
    let app = build(true).await.unwrap();
    assert!(build(false).await.is_err());
    db.bootstrap("fixture", "test@example.test", PASSWORD)
        .await
        .unwrap();
    assert!(
        db.bootstrap("other", "other@example.test", PASSWORD)
            .await
            .is_err()
    );
    let login = json!({"username":"fixture","password":PASSWORD});
    let path = "sign-in/username";
    send(
        &app,
        "",
        path,
        json!({"username":"fixture","password":"invalid"}),
        401,
    )
    .await;
    let (_, c) = send(&app, "", path, login.clone(), 200).await;
    assert!(!c.is_empty());
    let me = send(&app, &c, "get-session", Value::Null, 200).await.0;
    assert_eq!(me["user"]["role"], "superadmin");
    flow::check(
        &app,
        &c,
        &db,
        me["session"]["activeOrganizationId"].as_str().unwrap(),
    )
    .await;
    send(&app, &c, "sign-out", json!({}), 200).await;
    assert!(
        send(&app, &c, "get-session", Value::Null, 200)
            .await
            .0
            .is_null()
    );
    let (_, c) = send(&app, "", path, login, 200).await;
    revoke::check(&app, &c, &db).await;
}
