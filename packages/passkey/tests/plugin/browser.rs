use super::*;
use axum::response::Response;

const CREATE: &str = "generate-register-options";
const GET: &str = "generate-authenticate-options";
const REGISTER: &str = "verify-registration";
const AUTH: &str = "verify-authentication";

#[tokio::test]
async fn managed_routes_stay_private() {
    let app = host::app(true);
    for get in [CREATE, GET] {
        send(&app, get, "first", Value::Null, 404).await;
    }
    for post in [REGISTER, AUTH] {
        send(&app, post, "first", json!({"response":{}}), 404).await;
    }
}

async fn call(app: &Router, path: &str, cookie: &str, body: Value) -> Response {
    let req = Request::builder()
        .method(if body.is_null() { "GET" } else { "POST" })
        .uri(format!("/passkey/{path}"))
        .header("session", "first")
        .header("admitted", "yes")
        .header("cookie", cookie)
        .header("content-type", "application/json");
    app.clone()
        .oneshot(req.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap()
}
async fn read(r: Response) -> Value {
    assert_eq!(r.status(), 200);
    serde_json::from_slice(&to_bytes(r.into_body(), 32768).await.unwrap()).unwrap()
}
async fn start(app: &Router, path: &str) -> (Value, String) {
    let r = call(app, path, "", Value::Null).await;
    let cookie = r.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    (read(r).await, cookie)
}

#[tokio::test]
async fn host_configuration_and_registration_callback() {
    let app = host::app(false);
    send(&app, GET, "", Value::Null, 401).await;
    send(
        &app,
        &format!("{CREATE}?authenticatorAttachment=invalid"),
        "first",
        Value::Null,
        400,
    )
    .await;
    let (auth, _) = start(&app, GET).await;
    assert_eq!(auth["extensions"]["fixture"], true);
    assert!(auth.get("allowCredentials").is_none());
    let mut key = SoftPasskey::new(true);
    for context in ["reject", "accepted"] {
        let (out, token) = start(&app, &format!("{CREATE}?context={context}")).await;
        assert_eq!(out["extensions"]["credProps"], true);
        assert_eq!(out["extensions"]["fixture"], true);
        assert_eq!(out["rp"]["name"], "Fixture");
        assert_eq!(
            out["pubKeyCredParams"],
            json!([{"alg":-7,"type":"public-key"}])
        );
        let opts = json!({"publicKey":out});
        let reg = key
            .do_registration(
                Url::parse(ORIGIN).unwrap(),
                serde_json::from_value(opts).unwrap(),
            )
            .unwrap();
        let r = call(&app, REGISTER, &token, json!({"response":reg})).await;
        if context == "reject" {
            assert_eq!(r.status(), 401);
            assert_eq!(
                send(&app, "list-user-passkeys", "first", Value::Null, 200).await,
                json!([])
            );
        } else {
            let item = read(r).await;
            assert_eq!(item["name"], "Fixture fallback");
        }
    }
    for (code, status) in [("wrong", 401), ("fixture", 200)] {
        let (out, token) = start(&app, GET).await;
        let opts = json!({"publicKey":out});
        let signed = key
            .do_authentication(
                Url::parse(ORIGIN).unwrap(),
                serde_json::from_value(opts).unwrap(),
            )
            .unwrap();
        let proof = json!({"response":signed,"code":code});
        let r = call(&app, AUTH, &token, proof).await;
        assert_eq!(r.status(), status);
    }
}
