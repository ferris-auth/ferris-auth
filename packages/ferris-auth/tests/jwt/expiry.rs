use super::*;
use std::time::Duration;

#[tokio::test]
async fn automatic_rotation_and_grace_deadline() {
    let db = libsql::Builder::new_local(":memory:")
        .build()
        .await
        .unwrap();
    let c = db.connect().unwrap();
    c.execute_batch(include_str!("../../src/db/protocol/jwt.sql"))
        .await
        .unwrap();
    let mut opts = JwtOptions::new(BASE);
    opts.rotation = Some(1);
    opts.grace = 2;
    let config =
        json!({"active":"test","keys":[{"id":"test","key":URL_SAFE_NO_PAD.encode([5;32])}]});
    let first = StoredJwt::new(opts.clone(), &config.to_string()).unwrap();
    let second = StoredJwt::new(opts, &config.to_string()).unwrap();
    let old = first.initialize(&c).await.unwrap()["keys"][0].clone();
    let raw = first.sign_jwt(&c, json!({"sub":"user"})).await.unwrap();
    tokio::time::sleep(Duration::from_millis(1100)).await;
    let after = second.get_jwks(&c).await.unwrap();
    assert_ne!(after["keys"][0], old);
    assert_eq!(after["keys"][1], old);
    assert!(first.verify_jwt(&c, &raw, None).await.is_some());
    tokio::time::sleep(Duration::from_millis(2000)).await;
    assert!(second.verify_jwt(&c, &raw, None).await.is_none());
    assert!(
        !first.get_jwks(&c).await.unwrap()["keys"]
            .as_array()
            .unwrap()
            .contains(&old)
    );
}

#[tokio::test]
async fn persisted_http() {
    use crate::routes::send;
    let dir = tempfile::tempdir().unwrap();
    let db = std::sync::Arc::new(
        libsql::Builder::new_local(dir.path().join("test.db"))
            .build()
            .await
            .unwrap(),
    );
    let c = db.connect().unwrap();
    c.execute_batch(include_str!("../../src/db/protocol/jwt.sql"))
        .await
        .unwrap();
    let jwt = service(1, 30);
    let app = jwt
        .session_router(
            move || db.connect().ok(),
            BASE,
            |_| async {
                Some(SessionClaims {
                    subject: "fixture".into(),
                    payload: json!({}),
                })
            },
        )
        .unwrap();
    assert!(jwt.initialize(&c).await.is_some());
    let cookie = format!("__Host-better-auth.session_token={}", "b".repeat(43));
    let response = send(&app, "/token", BASE, &cookie, 200).await;
    let raw = response["token"].as_str().unwrap();
    let other = service(1, 30);
    let rotated = other.rotate(&c).await.unwrap();
    assert_eq!(send(&app, "/jwks", "", "", 200).await, rotated);
    assert!(other.verify_jwt(&c, raw, None).await.is_some());
    send(&app, "/verify", BASE, &cookie, 404).await;
}
