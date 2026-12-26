#[path = "key_request_session/fixture.rs"]
mod fixture;

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use ferris_auth::adapters::Adapter;
use fixture::Fixture;
use serde_json::Value;
use tower::ServiceExt;

const BROWSER: [(&str, &str); 3] = [
    ("sec-fetch-site", "same-origin"),
    ("sec-fetch-mode", "cors"),
    ("sec-fetch-dest", "empty"),
];

async fn call(
    app: &Router,
    method: &str,
    path: &str,
    cookie: &str,
    headers: &[(&str, &str)],
) -> (StatusCode, Value) {
    let mut req = Request::builder()
        .method(method)
        .uri(path)
        .header("cookie", cookie);
    for (key, value) in headers {
        req = req.header(*key, *value);
    }
    let response = app
        .clone()
        .oneshot(req.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 4096).await.unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn direct() {
    run(Adapter::default()).await;
}

#[cfg(feature = "sea-orm")]
#[tokio::test]
async fn sea_orm() {
    run(Adapter::SeaOrm(ferris_auth::adapters::SeaOrmAdapter)).await;
}

async fn run(adapter: Adapter) {
    let f = Fixture::new(adapter).await;
    let path = "/api/auth/get-session";
    let with = |extra: &[(&'static str, &'static str)]| [BROWSER.as_slice(), extra].concat();
    let valid = with(&[("host", "example.test:443")]);
    let browser = |cookie| call(&f.enabled, "GET", path, cookie, &valid);
    assert_eq!(browser("").await, (StatusCode::OK, Value::Null));
    assert_eq!(browser(&f.cookie).await.1["user"]["username"], "fixture");
    assert_eq!(
        call(
            &f.enabled,
            "GET",
            "https://example.test/api/auth/get-session",
            &f.cookie,
            &BROWSER
        )
        .await
        .1["user"]["username"],
        "fixture"
    );

    let explicit = [
        ("origin", "https://example.test"),
        ("host", "auth.example.test"),
    ];
    assert_eq!(
        call(&f.enabled, "GET", path, &f.cookie, &explicit).await.1["user"]["username"],
        "fixture"
    );
    for extra in [
        vec![],
        vec![("host", "other.example.test")],
        vec![("host", "example.test:99999")],
        vec![("x-forwarded-host", "example.test")],
        vec![("host", "example.test"), ("host", "example.test")],
        vec![("host", "example.test"), ("origin", "null")],
        vec![
            ("host", "example.test"),
            ("origin", "https://other.example.test"),
        ],
        vec![("host", "example.test"), ("sec-fetch-site", "same-site")],
        vec![("host", "example.test"), ("x-api-key", "fixture")],
        vec![
            ("host", "example.test"),
            ("authorization", "Bearer fixture"),
        ],
    ] {
        assert_eq!(
            call(&f.enabled, "GET", path, &f.cookie, &with(&extra))
                .await
                .0,
            403
        );
    }
    assert_eq!(
        call(
            &f.enabled,
            "GET",
            path,
            &f.cookie,
            &[("host", "example.test"), ("sec-fetch-site", "same-site")]
        )
        .await
        .0,
        403
    );
    for (method, route) in [
        ("HEAD", path),
        ("POST", "/api/auth/sign-out"),
        ("OPTIONS", path),
        ("GET", "/api/auth/organization/list"),
    ] {
        assert_eq!(
            call(&f.enabled, method, route, &f.cookie, &valid).await.0,
            403
        );
    }
    assert_eq!(browser(&f.cookie).await.1["user"]["username"], "fixture");
    assert_eq!(
        call(
            &f.enabled,
            "POST",
            "/api/auth/sign-out",
            &f.cookie,
            &explicit
        )
        .await
        .0,
        200
    );
    assert_eq!(browser(&f.cookie).await, (StatusCode::OK, Value::Null));
}
