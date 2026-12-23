use axum::{
    body::{Body, to_bytes},
    http::{Method, Request},
};
use better_auth::{Builder, Config, bootstrap, plugins::*};
use serde_json::json;
use tower::ServiceExt;

const ORIGIN: &str = "https://console.example.test";
async fn request(
    app: &axum::Router,
    method: Method,
    path: &str,
    cookie: &str,
    data: Body,
) -> axum::response::Response {
    let req = Request::builder()
        .method(method)
        .uri(format!("/api/auth/{path}"))
        .header("Origin", ORIGIN)
        .header("Cookie", cookie)
        .header("Content-Type", "application/json")
        .body(data)
        .unwrap();
    app.clone().oneshot(req).await.unwrap()
}

#[tokio::test]
async fn selection_is_explicit_and_sessions_survive_adapter_changes() {
    let dir = tempfile::tempdir().unwrap();
    let db = std::sync::Arc::new(
        libsql::Builder::new_local(dir.path().join("fixture.db"))
            .build()
            .await
            .unwrap(),
    );
    let plain = Builder::default;
    let mut cookie = String::new();
    let password = "private local fixture password";
    for (name, b) in [
        ("libsql", plain()),
        #[cfg(feature = "sea-orm")]
        (
            "sea-orm",
            plain().adapter(better_auth::adapters::SeaOrmAdapter),
        ),
        ("libsql", plain()),
    ] {
        assert_eq!(b.adapter_name(), name);
        let app = b
            .plugin(username())
            .unwrap()
            .plugin(admin())
            .unwrap()
            .plugin(organization(false))
            .unwrap()
            .build(
                db.clone(),
                Config {
                    origin: ORIGIN.into(),
                    turnstile: None,
                    factor_keyring: None,
                },
            )
            .await
            .unwrap();
        if cookie.is_empty() {
            bootstrap(&db, "fixture", "owner@example.test", password)
                .await
                .unwrap();
        } else {
            let res = request(&app, Method::GET, "get-session", &cookie, Body::empty()).await;
            let body = to_bytes(res.into_body(), 4096).await.unwrap();
            let session: serde_json::Value = serde_json::from_slice(&body).unwrap();
            assert_eq!(session["user"]["username"], "fixture");
            assert_eq!(
                request(&app, Method::POST, "sign-out", &cookie, Body::empty())
                    .await
                    .status(),
                200
            );
            let res = request(&app, Method::GET, "get-session", &cookie, Body::empty()).await;
            assert_eq!(
                to_bytes(res.into_body(), 4).await.unwrap().as_ref(),
                b"null"
            );
        }
        let body = json!({"username":"fixture","password":password});
        let res = request(
            &app,
            Method::POST,
            "sign-in/username",
            "",
            Body::from(body.to_string()),
        )
        .await;
        assert_eq!(res.status(), 200);
        cookie = res.headers()["set-cookie"]
            .to_str()
            .unwrap()
            .split(';')
            .next()
            .unwrap()
            .to_owned();
    }
}
