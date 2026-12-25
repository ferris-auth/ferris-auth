#![cfg(feature = "sea-orm")]
use ferris_auth::plugins::jwt::{Jwt, JwtOptions, SessionClaims};
use serde_json::json;
const BASE: &str = "https://auth.example.org";
fn now() -> i64 {
    jsonwebtoken::get_current_timestamp() as i64
}

#[test]
fn server_claims_and_verification() {
    let mut options = JwtOptions::new(BASE);
    options.lifetime = 60;
    options.audience = "resource".into();
    let jwt = Jwt::new(options.clone()).unwrap();
    let other = Jwt::new(options).unwrap();
    let t = now();
    let sign = |p| jwt.sign_jwt(p).unwrap();
    let raw = sign(json!({"sub":"s","iat":t,"jti":"test","scope":"read"}));
    let claims = jwt.verify_jwt(&raw, None).unwrap();
    assert_eq!(
        claims,
        json!({"sub":"s","iat":t,"jti":"test","scope":"read","iss":BASE,"aud":"resource","exp":t+60})
    );
    assert!(other.verify_jwt(&raw, None).is_none());
    assert!(jwt.verify_jwt(&raw, Some("other")).is_none());
    let alternate = sign(json!({"sub":"s","iss":"alternate"}));
    assert!(jwt.verify_jwt(&alternate, None).is_none());
    assert!(jwt.verify_jwt(&alternate, Some("alternate")).is_some());
    for payload in [
        json!({}),
        json!({"sub":""}),
        json!({"sub":"s","aud":"wrong"}),
        json!({"sub":"s","nbf":t+45}),
    ] {
        assert!(jwt.verify_jwt(&sign(payload), None).is_none());
    }
    for payload in [
        json!({"exp":t}),
        json!({"iat":t,"exp":t+61}),
        json!({"iat":t+50}),
        json!({"iat":i64::MAX}),
    ] {
        assert!(jwt.sign_jwt(payload).is_none());
    }
    assert!(jwt.verify_jwt("malformed", None).is_none());
}

#[test]
fn overlap_and_revocation() {
    for grace in [0, 60] {
        let mut opts = JwtOptions::new(BASE);
        opts.grace = grace;
        let jwt = Jwt::new(opts).unwrap();
        let first = jwt.sign_jwt(json!({"sub":"s"})).unwrap();
        let old = jsonwebtoken::decode_header(&first).unwrap().kid.unwrap();
        let new = jwt.clone().rotate().unwrap();
        assert_ne!(old, new);
        let keys = jwt.get_jwks().unwrap()["keys"].as_array().unwrap().clone();
        assert_eq!(keys.len(), if grace == 0 { 1 } else { 2 });
        assert_eq!(keys[0]["kid"], new);
        if grace != 0 {
            assert_eq!(keys[1]["kid"], old);
        }
        assert_eq!(jwt.verify_jwt(&first, None).is_some(), grace != 0);
        let next = jwt.sign_jwt(json!({"sub":"s"})).unwrap();
        assert_eq!(
            jsonwebtoken::decode_header(&next).unwrap().kid.unwrap(),
            new
        );
        assert!(jwt.verify_jwt(&next, None).is_some());
    }
}
#[path = "jwt/options.rs"]
mod options;
#[path = "jwt/routes.rs"]
mod routes;
#[path = "jwt/stored.rs"]
mod stored;
