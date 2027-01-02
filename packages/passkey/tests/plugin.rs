use axum::{
    Router,
    body::{Body, to_bytes},
    http::Request,
};
use ferris_auth_passkey::host::AuthResult;
use serde_json::{Value, json};
use tower::ServiceExt;
use webauthn_authenticator_rs::{prelude::*, softpasskey::SoftPasskey};
use webauthn_rs::prelude::Url;
#[path = "plugin/host.rs"]
mod host;
#[path = "plugin/storage.rs"]
mod storage;
#[path = "plugin/verified.rs"]
mod verified;
const ORIGIN: &str = "https://fixture.example.test";
#[path = "plugin/policy.rs"]
mod policy;
const FINISH: &str = "finish";

async fn send(app: &Router, path: &str, session: &str, body: Value, status: u16) -> Value {
    let mut req = Request::builder()
        .uri(format!("/passkey/{path}"))
        .header("content-type", "application/json");
    if !body.is_null() {
        req = req.method("POST")
    }
    if !session.is_empty() {
        req = req.header("session", session)
    }
    let res = app
        .clone()
        .oneshot(req.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), status, "{path}");
    if status != 200 {
        return Value::Null;
    }
    let bytes = to_bytes(res.into_body(), 32768).await.unwrap();
    if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap()
    }
}

async fn begin(app: &Router, key: &mut SoftPasskey) -> Value {
    let v = send(app, "register", "first", json!({"password":"fixture"}), 200).await;
    let o = json!({"publicKey":v["options"]});
    assert_eq!(
        o["publicKey"]["authenticatorSelection"]["userVerification"],
        "required"
    );
    let reg = key
        .do_registration(Url::parse(ORIGIN).unwrap(), serde_json::from_value(o).unwrap())
        .unwrap();
    json!({"handle":v["handle"],"credential":reg})
}

#[tokio::test]
async fn binds_session_and_consumes_failed_attempts() {
    let app = host::app(false);
    let mut key = SoftPasskey::new(true);
    let data = begin(&app, &mut key).await;
    send(&app, FINISH, "second", data.clone(), 401).await;
    send(&app, FINISH, "first", data, 401).await;
    send(&app, "register", "", json!({"password":"fixture"}), 401).await;
}

#[tokio::test]
async fn round_trip_with_second_factor_and_revocation() {
    let app = host::app(false);
    let mut key = SoftPasskey::new(true);
    let data = begin(&app, &mut key).await;
    send(&app, FINISH, "first", data, 204).await;
    let login = json!({"username":"fixture"});
    for (code, status) in [("wrong", 401), ("fixture", 200)] {
        let start = send(&app, "login", "", login.clone(), 200).await;
        assert_eq!(start["options"]["userVerification"], "required");
        let o = json!({"publicKey":start["options"]});
        let assertion = key
            .do_authentication(Url::parse(ORIGIN).unwrap(), serde_json::from_value(o).unwrap())
            .unwrap();
        let proof = json!({"handle":start["handle"],"credential":assertion,"code":code});
        send(&app, FINISH, "", proof.clone(), status).await;
        send(&app, FINISH, "", proof, 401).await;
    }
    let keys = send(&app, "list-user-passkeys", "first", Value::Null, 200).await;
    assert_eq!(keys[0]["createdAt"], Value::Null);
    use base64::{Engine, engine::general_purpose::STANDARD};
    let cose = STANDARD.decode(keys[0]["publicKey"].as_str().unwrap()).unwrap();
    let fields: std::collections::BTreeMap<i32, serde_cbor_2::Value> =
        serde_cbor_2::from_slice(&cose).unwrap();
    assert_eq!(fields.keys().copied().collect::<Vec<_>>(), [-3, -2, -1, 1, 3]);
    send(&app, "delete-passkey", "first", json!({"id":keys[0]["id"]}), 200).await;
    send(&app, "login", "", login, 401).await;
}
#[path = "plugin/browser.rs"]
mod browser;
