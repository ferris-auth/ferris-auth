use super::*;

#[tokio::test]
async fn standalone_signup_requires_the_configured_challenge_before_writing() {
    let f = fixture::setup().await;
    let app = crate::Builder::default()
        .adapter(crate::adapters::selected())
        .plugin(username_with_signup())
        .unwrap()
        .plugin(admin())
        .unwrap()
        .plugin(organization(false))
        .unwrap()
        .build(
            f.database.clone(),
            crate::Config {
                origin: ORIGIN.into(),
                factor_keyring: None,
                turnstile: Some(("fixture-site".into(), "fixture-secret".into())),
            },
        )
        .await
        .unwrap();
    let response = submit(
        &app,
        json!({"name":"Challenge","email":"challenge@example.test",
            "password":PASSWORD,"username":"challenge"}),
    )
    .await;
    assert_eq!(response.status(), 401);
    assert!(!response.headers().contains_key("set-cookie"));
    for table in ["user", "account", "member", "session", "organization"] {
        assert_eq!(f.count(table).await, 0, "{table}");
    }
}
