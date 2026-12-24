use super::*;
use crate::auth::tests::{body, request};
use crate::plugins::*;
use axum::{Router, http::Method};
use serde_json::{Value, json};

mod challenge;
mod fixture;
mod rollback;

const PATH: &str = "/api/auth/sign-up/email";
const PASSWORD: &str = "synthetic signup password";
const ORIGIN: &str = "https://console.example.test";

async fn submit(app: &Router, input: Value) -> Response {
    request(app, Method::POST, PATH, "", Some(input)).await
}

#[tokio::test]
async fn standalone_signup_normalizes_without_granting_access() {
    let f = fixture::setup().await;
    let default = fixture::app(&f.database, username()).await;
    let disabled = submit(&default, json!({})).await;
    assert_eq!(disabled.status(), 404);
    let managed = fixture::managed(&f.database);
    assert_eq!(
        request(
            &managed,
            Method::POST,
            "/sign-up/email",
            "",
            Some(json!({}))
        )
        .await
        .status(),
        404
    );
    let before = f.with_display_order(UsernameValidationOrder::BeforeNormalization);
    let after = f.with_display_order(UsernameValidationOrder::AfterNormalization);
    let invalid = submit(
        &before,
        json!({"name":"Synthetic","email":"denied@example.test",
        "password":PASSWORD,"username":"denied","displayUsername":" Ada "}),
    )
    .await;
    assert_eq!(invalid.status(), 400);
    assert_eq!(body(invalid).await["code"], "INVALID_DISPLAY_USERNAME");
    assert_eq!(f.count("user").await, 0);

    for (tag, username, display, expected_username, expected_display) in [
        (
            "normalized",
            Some(" New.Name "),
            Some(" Ada "),
            "new.name",
            "ADA",
        ),
        ("inferred", None, Some(" Grace "), "grace", "GRACE"),
        ("fallback", Some(" Raw.Name "), None, "raw.name", "RAW.NAME"),
    ] {
        let email = format!("{tag}@example.test");
        let reply = submit(
            &after,
            json!({"name":"Synthetic","email":email,
            "password":PASSWORD,"username":username,"displayUsername":display}),
        )
        .await;
        assert_eq!(reply.status(), 200);
        assert!(!reply.headers().contains_key("set-cookie"));
        let out = body(reply).await;
        assert_eq!(out.as_object().unwrap().len(), 2);
        assert!(out["token"].is_null());
        let user = &out["user"];
        assert_eq!(user["email"], email);
        assert_eq!(user["emailVerified"], false);
        assert_eq!(user["username"], expected_username);
        assert_eq!(user["displayUsername"], expected_display);
        assert_eq!(user["role"], "user");
        assert!(!out.to_string().contains(PASSWORD));
        f.check_credential(
            user["id"].as_str().unwrap(),
            expected_username,
            expected_display,
        )
        .await;
    }
    let unseated = request(
        &after,
        Method::POST,
        "/api/auth/sign-in/username",
        "",
        Some(json!({"username":"new.name","password":PASSWORD})),
    )
    .await;
    assert_eq!(unseated.status(), 401);
    assert!(!unseated.headers().contains_key("set-cookie"));
    assert_eq!(f.count("user").await, 3);
    assert_eq!(f.count("account").await, 3);
    assert_eq!(f.count("member").await, 0);
    assert_eq!(f.count("session").await, 0);
    assert_eq!(f.count("organization").await, 0);
}
