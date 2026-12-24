#![cfg(feature = "postgres")]
use better_auth_core::transport::{Connection, Database, Row};
use sea_orm::{ConnectOptions, DbBackend, Statement};

fn sql(s: &str) -> Statement {
    Statement::from_string(DbBackend::Postgres, s)
}
async fn one(c: &Connection, s: &str) -> Row {
    c.query_pg(sql(s))
        .await
        .unwrap()
        .next()
        .await
        .unwrap()
        .unwrap()
}

#[test]
fn disconnected() {
    fn shared<T: Send + Sync>() {}
    shared::<Connection>();
    shared::<Database>();
    assert!(Database::postgres(Default::default()).is_err());
}

#[tokio::test]
#[ignore = "requires TEST_PG disposable local socket directory"]
async fn transport() {
    let dir = std::env::var("TEST_PG").unwrap();
    assert!(
        dir.starts_with('/')
            && dir
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"/._-".contains(&b))
    );
    let mut opt = ConnectOptions::new(format!(
        "postgres://postgres@localhost/postgres?host={dir}&sslmode=disable"
    ));
    opt.max_connections(1)
        .sqlx_logging(false)
        .record_stmt_in_spans(false);
    let db = sea_orm::Database::connect(opt).await.unwrap();
    let c = Database::postgres(db).unwrap().connect().unwrap();
    assert!(c.is_postgres() && c.sqlite().is_err());
    let r=one(&c,r#"SELECT inet_server_addr() IS NULL AS "A",1::int2 a,2 b,3::bigint c,'x'::bytea d,NULL::text e"#).await;
    assert_eq!(r.column_count(), 6);
    assert_eq!(r.column_name(0), Some("A"));
    for (i, v) in [1, 1, 2, 3].into_iter().enumerate() {
        assert_eq!(r.get::<i64>(i as i32).unwrap(), v)
    }
    assert_eq!(r.get::<Vec<u8>>(4).unwrap(), b"x");
    assert_eq!(r.get::<Option<String>>(5).unwrap(), None);
    assert!(r.get::<Option<i64>>(5).is_err());
    assert!(r.get_value(-1).is_err() && r.get_value(6).is_err());
    for s in ["SELECT 1 a,2 a", "SELECT NULL::float8"] {
        assert!(c.query_pg(sql(s)).await.is_err());
    }
    c.execute_pg(sql("CREATE TEMP TABLE t(n int primary key)"))
        .await
        .unwrap();
    for i in 0..4 {
        let tx = c.transaction().await.unwrap();
        assert_eq!(
            one(&tx, "SHOW transaction_isolation")
                .await
                .get::<String>(0)
                .unwrap(),
            "serializable"
        );
        let ins = Statement::from_sql_and_values(
            DbBackend::Postgres,
            "INSERT INTO t VALUES($1)",
            [i.into()],
        );
        assert_eq!(tx.execute_pg(ins).await.unwrap(), 1);
        match i {
            0 => tx.commit().await.unwrap(),
            1 => tx.rollback().await.unwrap(),
            2 => drop(tx),
            _ => {
                let err = tx
                    .execute_pg(sql("INSERT INTO t VALUES ('private_fixture')"))
                    .await
                    .unwrap_err();
                assert!(!err.to_string().contains("private_fixture"));
                assert!(tx.commit().await.is_err());
            }
        }
    }
    assert_eq!(
        one(&c, "SELECT count(*) FROM t")
            .await
            .get::<i64>(0)
            .unwrap(),
        1
    );
    let tx = c
        .transaction_with_behavior(libsql::TransactionBehavior::ReadOnly)
        .await
        .unwrap();
    assert_eq!(
        one(&tx, "SHOW transaction_read_only")
            .await
            .get::<String>(0)
            .unwrap(),
        "on"
    );
    assert!(
        tx.execute_pg(Statement::from_string(DbBackend::Sqlite, "SELECT 1"))
            .await
            .is_err()
    );
    assert!(tx.commit().await.is_err());
    let tx = c.transaction().await.unwrap();
    {
        let mut op = Box::pin(tx.query_pg(sql("SELECT pg_sleep(0.05)")));
        std::future::poll_fn(|cx| {
            assert!(op.as_mut().poll(cx).is_pending());
            std::task::Poll::Ready(())
        })
        .await;
    }
    assert!(tx.commit().await.is_err());
}
