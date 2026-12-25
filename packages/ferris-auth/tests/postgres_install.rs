#![cfg(feature = "postgres")]

use auth_core::transport::Decode;
use ferris_auth::{Builder, Config, Postgres, adapters::SeaOrmAdapter};
use sea_orm::{DbBackend, Statement};

fn stmt(sql: &'static str) -> Statement {
    Statement::from_string(DbBackend::Postgres, sql)
}

async fn read<T: Decode>(db: &Postgres, sql: &'static str) -> T {
    db.connection()
        .unwrap()
        .query_pg(stmt(sql))
        .await
        .unwrap()
        .next()
        .await
        .unwrap()
        .unwrap()
        .get(0)
        .unwrap()
}

async fn exec(db: &Postgres, sql: &'static str) {
    db.connection()
        .unwrap()
        .execute_pg(stmt(sql))
        .await
        .unwrap();
}

fn config() -> Config {
    Config {
        origin: "https://auth.example.test".into(),
        factor_keyring: None,
        turnstile: None,
    }
}

#[tokio::test]
#[ignore = "requires empty disposable database auth_install on TEST_PG Unix socket"]
async fn installer_rejects_foreign_objects_and_ambiguous_markers() {
    let path = std::env::var("TEST_PG").unwrap();
    assert!(
        path.starts_with('/')
            && path
                .bytes()
                .all(|b| { b.is_ascii_alphanumeric() || b"/._-".contains(&b) })
    );
    let db = Postgres::connect(
        &format!("postgres://postgres@localhost/auth_install?host={path}&sslmode=disable"),
        2,
    )
    .await
    .unwrap();
    let install = || {
        Builder::default()
            .adapter(SeaOrmAdapter)
            .build_postgres(&db, config())
    };
    let count_public = "SELECT count(*) FROM pg_tables WHERE schemaname='public'";
    assert_eq!(read::<i64>(&db, count_public).await, 0);

    exec(&db, "CREATE TABLE unrelated (n integer NOT NULL)").await;
    exec(&db, "INSERT INTO unrelated VALUES (42)").await;
    assert!(install().await.is_err());
    assert_eq!(read::<i64>(&db, count_public).await, 1);
    assert_eq!(
        read::<i64>(&db, "SELECT n::bigint FROM unrelated").await,
        42
    );
    exec(&db, "DROP TABLE unrelated").await;

    assert!(install().await.is_ok());
    let marker = read::<String>(&db, "SELECT version FROM auth_schema").await;
    let tables = read::<i64>(&db, count_public).await;
    assert!(tables > 1);
    exec(&db, "INSERT INTO auth_schema VALUES ('foreign-fixture')").await;
    assert!(install().await.is_err());
    assert_eq!(read::<i64>(&db, count_public).await, tables);
    assert_eq!(
        read::<i64>(&db, "SELECT count(*) FROM auth_schema").await,
        2
    );

    exec(
        &db,
        "DELETE FROM auth_schema WHERE version='foreign-fixture'",
    )
    .await;
    assert!(install().await.is_ok());
    assert_eq!(
        read::<String>(&db, "SELECT version FROM auth_schema").await,
        marker
    );
}
