use super::*;
use ferris_auth::Postgres;

#[tokio::test]
#[ignore = "requires an isolated jwt_fixture database on the TEST_PG Unix socket"]
async fn shared_postgres() {
    let path = std::env::var("TEST_PG").unwrap();
    assert!(
        path.starts_with("/tmp/auth-pg-")
            && path
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"/_-".contains(&b))
    );
    let uri = format!("postgres://postgres@localhost/jwt_fixture?host={path}&sslmode=disable");
    let db = Postgres::connect(&uri, 2).await.unwrap();
    let (a, b) = (db.connection().unwrap(), db.connection().unwrap());
    let first = service(1, 30);
    let second = service(1, 30);
    let (x, y) = tokio::join!(first.initialize(&a), second.initialize(&b));
    assert_eq!(x, y);
    assert_eq!(count(x), 1);
    let token = first.sign_jwt(&a, json!({"sub":"user"})).await.unwrap();
    assert!(second.verify_jwt(&b, &token, None).await.is_some());
    drop((a, b, db, first, second));
    let db = Postgres::connect(&uri, 2).await.unwrap();
    let c = db.connection().unwrap();
    let next = service(1, 30);
    assert!(next.verify_jwt(&c, &token, None).await.is_some());
    assert!(service(2, 30).rotate(&c).await.is_none());
    assert_eq!(count(next.rotate(&c).await), 2);
    assert!(service(1, 30).verify_jwt(&c, &token, None).await.is_some());
    assert!(service(1, 0).verify_jwt(&c, &token, None).await.is_none());
}
