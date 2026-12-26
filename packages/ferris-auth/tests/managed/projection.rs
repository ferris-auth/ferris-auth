use super::*;

#[tokio::test]
async fn a_consumer_can_project_only_an_issued_or_current_session() {
    use axum::{
        body::{Body, to_bytes},
        http::Request,
    };
    use serde_json::{Value, json};
    use tower::ServiceExt;

    const ORIGIN: &str = "https://console.example.test";
    const PASSWORD: &str = "synthetic host session fixture";
    let dir = tempfile::tempdir().unwrap();
    let db = Arc::new(
        libsql::Builder::new_local(dir.path().join("host.db"))
            .build()
            .await
            .unwrap(),
    );
    let profile = || {
        [
            username(),
            admin(),
            organization(true),
            two_factor(),
            passkey(),
        ]
        .into_iter()
        .fold(Builder::default(), |b, plugin| b.plugin(plugin).unwrap())
    };
    let config = || {
        Config {
        origin: ORIGIN.into(),
        factor_keyring: Some(r#"{"active":"fixture","keys":[{"id":"fixture","key":"AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE"}]}"#.to_owned().into()),
        turnstile: None,
    }
    };
    let _ = profile().build(db.clone(), config()).await.unwrap();
    ferris_auth::bootstrap(&db, "fixture", "fixture@example.test", PASSWORD)
        .await
        .unwrap();
    let app = profile().managed_routes(db, config(), "fixture", fixture_identity(|user, session, expires| {
        json!({"principal":user["username"],"sid":session["id"],"expires":expires})
    })).await.unwrap();
    let call = |method: &str, uri: &str, cookie: &str, body: Value| {
        app.clone().oneshot(
            Request::builder()
                .method(method)
                .uri(uri)
                .header("origin", ORIGIN)
                .header("content-type", "application/json")
                .header("cookie", cookie)
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
    };
    let failed = call(
        "POST",
        "/sign-in/username",
        "",
        json!({"username":"fixture","password":"invalid"}),
    )
    .await
    .unwrap();
    assert_eq!(failed.status(), 401);
    assert!(failed.headers().get("set-cookie").is_none());
    let issued = call(
        "POST",
        "/sign-in/username",
        "",
        json!({"username":"fixture","password":PASSWORD}),
    )
    .await
    .unwrap();
    assert_eq!(issued.status(), 200);
    let cookie = issued.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    let parse = |r: axum::response::Response| async move {
        serde_json::from_slice::<Value>(&to_bytes(r.into_body(), 8192).await.unwrap()).unwrap()
    };
    let created = parse(issued).await;
    assert_eq!(created["principal"], "fixture");
    assert!(created["expires"].is_i64());
    let read = call("GET", "/get-session", &cookie, Value::Null)
        .await
        .unwrap();
    assert_eq!(parse(read).await, created);
    let missing_origin = Request::get("/get-session")
        .header("host", "console.example.test")
        .header("sec-fetch-site", "same-origin")
        .header("sec-fetch-mode", "cors")
        .header("sec-fetch-dest", "empty")
        .header("cookie", &cookie)
        .body(Body::empty()).unwrap();
    assert_eq!(app.clone().oneshot(missing_origin).await.unwrap().status(), 403);
    let anonymous = call("GET", "/get-session", "", Value::Null).await.unwrap();
    assert!(parse(anonymous).await.is_null());
}
