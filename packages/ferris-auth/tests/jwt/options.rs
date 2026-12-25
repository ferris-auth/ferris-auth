use super::*;
use axum::{body::Body, http::Request};
use tower::ServiceExt;

#[test]
fn standalone_claim_defaults_and_header() {
    let jwt = Jwt::new(JwtOptions::new(BASE)).unwrap();
    let t = now();
    let raw = jwt
        .sign_jwt(json!({"sub":"user","iss":null,"aud":null,"exp":null,"iat":t}))
        .unwrap();
    let h = jsonwebtoken::decode_header(&raw).unwrap();
    assert!(h.typ.is_none());
    assert_eq!(h.alg, jsonwebtoken::Algorithm::EdDSA);
    assert_eq!(h.kid.unwrap(), jwt.get_jwks().unwrap()["keys"][0]["kid"]);
    assert_eq!(
        jwt.verify_jwt(&raw, None).unwrap(),
        json!({"sub":"user","iss":BASE,"aud":BASE,"iat":t,"exp":t+900})
    );
    let token = jwt
        .get_token(SessionClaims {
            subject: "user".into(),
            payload: json!({}),
        })
        .unwrap();
    assert!(jsonwebtoken::decode_header(&token).unwrap().typ.is_none());
    assert!(jwt.verify_jwt(&token, None).is_some());
}

#[tokio::test]
async fn discovery_uses_only_the_configured_literal_path() {
    let mut o = JwtOptions::new(BASE);
    for path in [
        "", "/", "relative", "/a/../b", "/token", "/{id}", "/:id", "/*tail", "/x?foo", "//keys",
    ] {
        o.jwks_path = path.into();
        assert!(Jwt::new(o.clone()).is_none());
    }
    o.jwks_path = "/.well-known/keys.json".into();
    let app = Jwt::new(o).unwrap().router();
    for (path, status) in [
        ("/jwks", 404),
        ("/token", 404),
        ("/.well-known/keys.json", 200),
    ] {
        let r = app
            .clone()
            .oneshot(Request::get(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(r.status(), status);
    }
}
