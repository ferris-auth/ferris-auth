use super::*;
use crate::auth::{
    admin::insert_admin,
    build,
    credentials::hash_password,
    tests::{body, request},
};
use axum::{
    http::{HeaderValue, Method},
    response::Response,
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use libsql::Connection;
use webauthn_rs::prelude::Url;
mod native;
mod username;
mod directory;
mod factors;
mod recovery;
mod switch;
mod passkeys;
mod passkey_manage;

const ORIGIN: &str = "https://console.example.test";
const PASSWORD: &str = "synthetic password for identity";
const LOGIN: &str = "/sign-in/username";

async fn setup() -> (tempfile::TempDir, Router, Connection, String) {
    let dir = tempfile::tempdir().unwrap();
    let db = libsql::Builder::new_local(dir.path().join("test.db"))
        .build()
        .await
        .unwrap();
    let mut p = auth_core::Registry::default();
    use crate::plugins::*;
    for item in [
        username(),
        admin(),
        organization(false),
        two_factor_with_issuer("Fixture Lab"),
        last_login_method(),
        passkey(),
    ] {
        p.register(item).unwrap()
    }
    crate::auth::schema::install(&db, &p, crate::adapters::selected())
        .await
        .unwrap();
    insert_admin(
        crate::adapters::selected(),
        &db,
        "fixture".into(),
        "test@example.test".into(),
        hash_password(PASSWORD).unwrap(),
    )
    .await
    .unwrap();
    let conn = db.connect().unwrap();
    let config =
        json!({"active":"test","keys":[{"id":"test","key":URL_SAFE_NO_PAD.encode([1;32])}]});
    let keys = Keyring::from_json(&config.to_string()).unwrap();
    let settings = Settings {
        enabled: Some(settings::Enabled::new(ORIGIN, Some(keys)).unwrap()),
        captcha: None,
    };
    let app = build(
        crate::storage::local(db.into()),
        HeaderValue::from_static(ORIGIN),
        settings,
        p,
        None,
        #[cfg(feature = "sea-orm")]
        crate::adapters::SeaOrmAdapter.into(),
        #[cfg(not(feature = "sea-orm"))]
        Default::default(),
    );
    let response = post(
        &app,
        "",
        LOGIN,
        json!({"username":"FIXTURE","password":PASSWORD}),
    )
    .await;
    assert_eq!(response.status(), 200);
    let cookie = response.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    (dir, app, conn, cookie)
}
async fn post(app: &Router, cookie: &str, path: &str, data: Value) -> Response {
    request(app, Method::POST, path, cookie, Some(data)).await
}
async fn get(app: &Router, cookie: &str, path: &str) -> Value {
    let r = request(app, Method::GET, path, cookie, None).await;
    assert_eq!(r.status(), 200, "{path}");
    body(r).await
}
#[tokio::test]
async fn captcha_rejects_partial_settings_foreign_responses_and_network_failure() {
    let site = Some("synthetic-site".to_string());
    assert!(turnstile::configure(ORIGIN, site.clone(), None).is_err());
    let gate = turnstile::configure(ORIGIN, site, Some("synthetic-secret".into()))
        .unwrap()
        .unwrap();
    let good = json!({"success":true,"hostname":"console.example.test","action":"login"});
    assert!(gate.accepts(&good));
    for field in ["success", "hostname", "action"] {
        let mut bad = good.clone();
        bad[field] = json!("unexpected");
        assert!(!gate.accepts(&bad));
    }
    let settings = Settings {
        enabled: None,
        captcha: Some(gate),
    };
    assert!(settings.challenge(None).await.is_err());
    assert!(settings.challenge(Some("simulated".into())).await.is_err());
}
mod lifecycle;
mod invitations;
mod active;
mod limits;
mod devices;
