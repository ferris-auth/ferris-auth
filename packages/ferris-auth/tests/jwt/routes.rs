use super::*;
use axum::{
    Router,
    body::{Body, to_bytes},
    http::Request,
};
use serde_json::Value;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use tower::ServiceExt;
pub(super) async fn send(
    app: &Router,
    path: &str,
    origin: &str,
    cookie: &str,
    status: u16,
) -> Value {
    let req = Request::builder()
        .method(if path == "/token" || path == "/jwks" {
            "GET"
        } else {
            "POST"
        })
        .uri(path)
        .header("origin", origin)
        .header("cookie", cookie)
        .body(Body::empty())
        .unwrap();
    let r = app.clone().oneshot(req).await.unwrap();
    assert_eq!(r.status(), status);
    if status == 404 {
        return Value::Null;
    }
    if path == "/token" && status == 200 {
        assert_eq!(r.headers()["cache-control"], "no-store");
    }
    serde_json::from_slice(&to_bytes(r.into_body(), 16384).await.unwrap()).unwrap()
}

#[tokio::test]
async fn jwks_only_then_live_session() {
    let jwt = Jwt::new(JwtOptions::new(BASE)).unwrap();
    let cookie = format!("__Host-better-auth.session_token={}", "a".repeat(43));
    send(&jwt.router(), "/token", BASE, &cookie, 404).await;
    let active = Arc::new(AtomicBool::new(true));
    let state = active.clone();
    let app = jwt
        .session_router(BASE, move |digest| {
            let live = state.load(Ordering::SeqCst);
            async move {
                assert_eq!(digest.len(), 43);
                assert_ne!(digest, "a".repeat(43));
                live.then(|| SessionClaims {
                    subject: "user".into(),
                    payload: json!({"id":"u","sub":"ignored"}),
                })
            }
        })
        .unwrap();
    for path in ["/sign", "/signJWT", "/verify", "/verifyJWT"] {
        send(&app, path, BASE, &cookie, 404).await;
    }
    let jwks = send(&app, "/jwks", "", "", 200).await;
    let key = &jwks["keys"][0];
    assert_eq!(key.as_object().unwrap().len(), 5);
    assert_eq!(key["alg"], "EdDSA");
    assert_eq!(key["crv"], "Ed25519");
    assert_eq!(key["kty"], "OKP");
    assert!(key["x"].is_string() && key.get("d").is_none());
    for (origin, c) in [
        (BASE, ""),
        ("https://other.example.org", &cookie[..]),
        (BASE, &format!("{cookie}; {cookie}")[..]),
    ] {
        assert_eq!(
            send(&app, "/token", origin, c, 401).await["code"],
            "UNAUTHORIZED"
        );
    }
    let response = send(&app, "/token", BASE, &cookie, 200).await;
    assert_eq!(response.as_object().unwrap().len(), 1);
    let token = response["token"].as_str().unwrap();
    assert_eq!(
        jsonwebtoken::decode_header(token).unwrap().kid.unwrap(),
        key["kid"]
    );
    let c = jwt.verify_jwt(token, None).unwrap();
    assert_eq!(c["sub"], "user");
    assert_eq!(c["id"], "u");
    assert_eq!(c["aud"], BASE);
    assert_eq!(c["exp"].as_i64().unwrap() - c["iat"].as_i64().unwrap(), 900);
    active.store(false, Ordering::SeqCst);
    send(&app, "/token", BASE, &cookie, 401).await;
}
