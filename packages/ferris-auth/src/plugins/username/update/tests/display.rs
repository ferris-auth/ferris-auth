use super::*;

#[tokio::test]
async fn standalone_display_validator_observes_configured_write_stage() {
    let (_folder, conn, app, _, cookie) = fixture::setup().await;
    let signup = request(
        &app,
        Method::POST,
        "/api/auth/sign-up/email",
        "",
        Some(json!({})),
    )
    .await;
    assert_eq!(signup.status(), 404);

    let configured = |validation_order| {
        app.clone().layer(Extension(UsernameDisplayOptions {
            normalize: |value| value.trim().to_ascii_uppercase(),
            validate: |value| {
                !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_uppercase())
            },
            validation_order,
        }))
    };
    let before = configured(UsernameValidationOrder::BeforeNormalization);
    let after = configured(UsernameValidationOrder::AfterNormalization);
    let denied = update(
        &before,
        &cookie,
        json!({"username":"new.name","displayUsername":" Ada "}),
    )
    .await;
    assert_eq!(denied.status(), 400);
    assert!(!denied.headers().contains_key("set-cookie"));
    assert_eq!(
        body(denied).await,
        json!({
           "code":"INVALID_DISPLAY_USERNAME","message":"Display username is invalid"
        })
    );
    let stored = conn
        .query("SELECT count(*) FROM user WHERE username='new.name'", ())
        .await
        .unwrap()
        .next()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stored.get::<i64>(0).unwrap(), 0);
    drop(stored); // Release the read before writing through the router.

    for (router, value, expected) in [
        (&before, "ADA", "ADA"),
        (&after, " Grace ", "GRACE"),
        (&app, "Mixed Case", "Mixed Case"),
    ] {
        let reply = update(router, &cookie, json!({"displayUsername":value})).await;
        assert_eq!(reply.status(), 200);
        assert_eq!(body(reply).await, json!({"status":true}));
        let session = request(router, Method::GET, "/api/auth/get-session", &cookie, None).await;
        assert_eq!(body(session).await["user"]["displayUsername"], expected);
    }
}

async fn update(app: &axum::Router, cookie: &str, data: Value) -> Response {
    request(
        app,
        Method::POST,
        "/api/auth/update-user",
        cookie,
        Some(data),
    )
    .await
}
