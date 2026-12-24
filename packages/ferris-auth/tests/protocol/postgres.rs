use super::*;
use ferris_auth::Postgres;

#[tokio::test]
#[ignore = "requires empty disposable database mcp_fixture on TEST_PG Unix socket"]
async fn postgres_flow() {
    let path = std::env::var("TEST_PG").unwrap();
    assert!(
        path.starts_with('/')
            && path
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"/._-".contains(&b))
    );
    let db = Postgres::connect(
        &format!("postgres://postgres@localhost/mcp_fixture?host={path}&sslmode=disable"),
        2,
    )
    .await
    .unwrap();
    let svc = service();
    let _first = builder(svc.clone())
        .build_postgres(&db, config())
        .await
        .unwrap();
    svc.provision(&db.connection().unwrap()).await.unwrap();
    db.bootstrap("sample", "sample@example.test", PASSWORD)
        .await
        .unwrap();
    let app = builder(svc).build_postgres(&db, config()).await.unwrap();
    let cookie = login(&app).await;
    contract(&app, &cookie).await;
    let live = issue(&app, &cookie).await;
    let r = send(&app, "/api/auth/sign-out", &cookie, "", Some("{}".into())).await;
    assert!(r.0 < 300);
    call(&app, &live, 401).await;
}
