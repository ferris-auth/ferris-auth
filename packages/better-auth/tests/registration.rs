use axum::{Router, body::Body, http::Request};
use better_auth::{Builder, Config, bootstrap, plugins::*};
use std::sync::Arc;
use tower::ServiceExt;
const ORIGIN: &str = "https://console.example.test";
fn config() -> Config {
    Config {
        origin: ORIGIN.into(),
        factor_keyring: None,
        turnstile: None,
    }
}
async fn hit(app: &Router, path: &str, method: &str, password: &str) -> (u16, Vec<String>) {
    let req = Request::builder()
        .uri(format!("/api/auth/{path}"))
        .method(method)
        .header("origin", ORIGIN)
        .header("content-type", "application/json")
        .body(Body::from(
            serde_json::json!({"username":"sample","password":password}).to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    (
        res.status().as_u16(),
        res.headers()
            .get_all("set-cookie")
            .iter()
            .map(|v| v.to_str().unwrap().to_string())
            .collect(),
    )
}
#[test]
fn ordered() {
    let b = Builder::default()
        .plugin(organization(false))
        .unwrap()
        .plugin(username())
        .unwrap();
    assert_eq!(
        b.plugins().ids().collect::<Vec<_>>(),
        ["organization", "username"]
    );
    assert!(b.plugin(username()).is_err());
    for p in [
        jwt(),
        mcp(),
        phone_number(),
        oauth_provider(),
        api_key(vec![KeyConfig::User, KeyConfig::User]),
    ] {
        assert!(Builder::default().plugin(p).is_err());
    }
}
#[tokio::test]
async fn switches() {
    for mode in 0..4 {
        let dir = tempfile::tempdir().unwrap();
        let db = Arc::new(
            libsql::Builder::new_local(dir.path().join("test"))
                .build()
                .await
                .unwrap(),
        );
        let mut b = Builder::default();
        if mode > 0 {
            b = b.plugin(organization(mode == 3)).unwrap()
        }
        if mode >= 2 {
            b = b.plugin(username()).unwrap().plugin(admin()).unwrap()
        }
        if mode == 3 {
            b = b
                .plugin(last_login_method())
                .unwrap()
                .plugin(api_key(vec![KeyConfig::User]))
                .unwrap();
            assert!(!b.plugins().key("organization"))
        }
        let app = b.build(db.clone(), config()).await.unwrap();
        let c = db.connect().unwrap();
        for (table, on) in [
            ("team", mode == 3),
            ("member", mode > 0),
            ("apikey", mode == 3),
            ("twoFactor", false),
            ("passkey", false),
        ] {
            let exists = c
                .query("select 1 from sqlite_schema where name=?", [table])
                .await
                .unwrap()
                .next()
                .await
                .unwrap()
                .is_some();
            assert_eq!(exists, on);
        }
        for (path, on) in [
            ("organization/list", mode > 0),
            ("organization/list-teams", mode == 3),
            ("api-key/list", mode == 3),
            ("passkey", false),
        ] {
            assert_eq!(hit(&app, path, "GET", "").await.0 != 404, on);
        }
        let path = "sign-in/username";
        let (code, cookies) = hit(&app, path, "POST", "wrong-password-here").await;
        assert!(cookies.is_empty());
        assert_eq!(code, if mode >= 2 { 401 } else { 404 });
        if mode < 2 {
            continue;
        }
        let pw = "fixture-password-only";
        bootstrap(&db, "sample", "sample@example.test", pw)
            .await
            .unwrap();
        let (status, jar) = hit(&app, path, "POST", pw).await;
        assert_eq!(status, 200);
        assert_eq!(
            jar.iter()
                .any(|s| s.contains("last_used_login_method=username;")),
            mode == 3
        );
        assert!(Builder::default().build(db, config()).await.is_err());
    }
}
