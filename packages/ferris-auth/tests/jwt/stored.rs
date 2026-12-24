use super::*;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use ferris_auth::plugins::jwt::StoredJwt;
use serde_json::Value;
fn service(n: u8, grace: u32) -> StoredJwt {
    let mut options = JwtOptions::new(BASE);
    options.grace = grace;
    let config =
        json!({"active":"fixture","keys":[{"id":"fixture","key":URL_SAFE_NO_PAD.encode([n;32])}]});
    StoredJwt::new(options, &config.to_string()).unwrap()
}
fn count(keys: Option<Value>) -> usize {
    keys.unwrap()["keys"].as_array().unwrap().len()
}

#[tokio::test]
async fn restart_and_shared_key_rotation() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("session.db");
    let db = libsql::Builder::new_local(&path).build().await.unwrap();
    let a = db.connect().unwrap();
    a.execute_batch(include_str!("../../src/db/protocol/jwt.sql"))
        .await
        .unwrap();
    let external = "INSERT INTO jwks (id,publicKey,privateKey,createdAt) VALUES ('other','{}','external:other',1)";
    a.execute(external, ()).await.unwrap();
    let b = db.connect().unwrap();
    let first = service(1, 30);
    let second = service(1, 30);
    assert!(first.get_jwks(&a).await.is_none());
    let (x, y) = tokio::join!(first.initialize(&a), second.initialize(&b));
    assert_eq!(x, y);
    assert_eq!(count(x), 1);
    let old = first.sign_jwt(&a, json!({"sub":"user"})).await.unwrap();
    assert!(second.verify_jwt(&b, &old, None).await.is_some());
    drop((a, b, db, first, second));
    let db = libsql::Builder::new_local(path).build().await.unwrap();
    let c = db.connect().unwrap();
    let restarted = service(1, 30);
    let peer = service(1, 30);
    assert!(restarted.verify_jwt(&c, &old, None).await.is_some());
    assert!(service(2, 30).initialize(&c).await.is_none());
    assert_eq!(count(restarted.rotate(&c).await), 2);
    assert!(peer.verify_jwt(&c, &old, None).await.is_some());
    let new = peer.sign_jwt(&c, json!({"sub":"user"})).await.unwrap();
    assert!(restarted.verify_jwt(&c, &new, None).await.is_some());
    let strict = service(1, 0);
    assert_eq!(count(strict.get_jwks(&c).await), 1);
    assert!(strict.verify_jwt(&c, &old, None).await.is_none());
    assert!(strict.verify_jwt(&c, &new, None).await.is_some());
    let q = "SELECT count(*) FROM jwks WHERE privateKey='external:other'";
    assert_eq!(
        c.query(q, ())
            .await
            .unwrap()
            .next()
            .await
            .unwrap()
            .unwrap()
            .get::<i64>(0)
            .unwrap(),
        1
    );
    c.execute(
        "DELETE FROM jwks WHERE privateKey LIKE 'ferris:session:v1:active:%'",
        (),
    )
    .await
    .unwrap();
    assert!(peer.sign_jwt(&c, json!({"sub":"user"})).await.is_none());
}
#[path = "expiry.rs"]
mod expiry;
#[cfg(feature = "postgres")]
#[path = "pg.rs"]
mod pg;
