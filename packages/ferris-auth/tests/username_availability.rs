use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use ferris_auth::{Builder, Config, adapters::Adapter, bootstrap_with, plugins::*};
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

const ORIGIN: &str = "https://console.example.test";

async fn availability(app: &Router, value: &str) -> (StatusCode, Value) {
    let request = Request::post("/api/auth/is-username-available")
        .header(header::ORIGIN, ORIGIN)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({"username": value}).to_string()))
        .unwrap();
    let result = app.clone().oneshot(request).await.unwrap();
    assert!(!result.headers().contains_key(header::SET_COOKIE));
    let code = result.status();
    let bytes = to_bytes(result.into_body(), 8192).await.unwrap();
    (code, serde_json::from_slice(&bytes).unwrap())
}

#[tokio::test]
async fn availability_can_validate_before_or_after_normalization() {
    let folder = tempfile::tempdir().unwrap();
    let db = Arc::new(
        libsql::Builder::new_local(folder.path().join("availability.db"))
            .build()
            .await
            .unwrap(),
    );
    #[cfg(not(feature = "sea-orm"))]
    let adapter = Adapter::default();
    #[cfg(feature = "sea-orm")]
    let adapter: Adapter = ferris_auth::adapters::SeaOrmAdapter.into();

    let app = |plugin| {
        let db = db.clone();
        async move {
            Builder::default()
                .adapter(adapter)
                .plugin(plugin)
                .unwrap()
                .plugin(admin())
                .unwrap()
                .plugin(organization(false))
                .unwrap()
                .build(
                    db.clone(),
                    Config {
                        origin: ORIGIN.into(),
                        factor_keyring: None,
                        turnstile: None,
                    },
                )
                .await
                .unwrap()
        }
    };
    let default = app(username()).await;
    bootstrap_with(
        adapter,
        &db,
        "alice",
        "alice@example.test",
        "synthetic availability fixture",
    )
    .await
    .unwrap();

    let configured = |validation_order| {
        username_with_availability(UsernameAvailabilityOptions {
            normalize: |value| value.trim().to_ascii_lowercase(),
            validation_order,
        })
    };
    let before = app(configured(UsernameValidationOrder::BeforeNormalization)).await;
    let after = app(configured(UsernameValidationOrder::AfterNormalization)).await;
    let invalid = (
        StatusCode::UNPROCESSABLE_ENTITY,
        json!({"code":"INVALID_USERNAME","message":"Username is invalid"}),
    );
    let ok = |available| (StatusCode::OK, json!({"available": available}));
    for value in [" ALICE ", " NEW.TEST "] {
        assert_eq!(availability(&default, value).await, invalid);
        assert_eq!(availability(&before, value).await, invalid);
    }
    assert_eq!(availability(&after, " ALICE ").await, ok(false));
    assert_eq!(availability(&after, " NEW.TEST ").await, ok(true));
    assert_eq!(
        availability(&after, " ! ").await,
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            json!({"code":"USERNAME_TOO_SHORT","message":"Username is too short"})
        )
    );
    // Ordinary mixed-case lookups retain the default namespace in all profiles.
    for router in [&default, &before, &after] {
        assert_eq!(availability(router, "aLiCe").await, ok(false));
    }
}
