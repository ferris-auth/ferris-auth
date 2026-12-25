use super::*;

#[tokio::test]
async fn managed_host_keeps_password_confirmation_routes_only() {
    let app = host::app(true);
    send(&app, "list-user-passkeys", "first", Value::Null, 404).await;
    for route in ["update-passkey", "delete-passkey"] {
        send(&app, route, "first", json!({}), 404).await;
    }
    send(&app, "register", "first", json!({"password":"wrong"}), 401).await;
    let data = begin(&app, &mut SoftPasskey::new(true)).await;
    send(&app, FINISH, "first", data, 204).await;
}

#[test]
fn relying_party_requires_exact_https_origin() {
    for bad in [
        "http://fixture.example.test",
        "https://fixture.example.test/path",
        "https://127.0.0.1",
    ] {
        assert!(ferris_auth_passkey::relying_party(bad).is_err());
    }
}

#[tokio::test]
async fn registration_rejects_another_origin() {
    let app = host::app(false);
    let start = send(&app, "register", "first", json!({"password":"fixture"}), 200).await;
    let opts = json!({"publicKey":start["options"]});
    let other = Url::parse("https://other.fixture.example.test").unwrap();
    let reg = SoftPasskey::new(true)
        .do_registration(other, serde_json::from_value(opts).unwrap())
        .unwrap();
    let data = json!({"handle":start["handle"],"credential":reg});
    send(&app, FINISH, "first", data, 401).await;
}
