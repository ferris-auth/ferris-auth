use super::*;
use Operation::*;
use libsql::{Builder, TransactionBehavior};

#[tokio::test]
async fn both_adapters_fail_closed_and_respect_the_callers_transaction() {
    let db = Builder::new_local(":memory:").build().await.unwrap();
    let db = db.connect().unwrap();
    db.execute_batch(
        "CREATE TABLE session(id TEXT,userId TEXT,token TEXT, expiresAt INTEGER);
        CREATE TABLE account(providerId TEXT,accountId TEXT,userId TEXT,password);
        INSERT INTO session VALUES('a','u','digest',99);
        INSERT INTO account VALUES('credential','u','u',42);",
    )
    .await
    .unwrap();
    for adapter in [
        Adapter::LibSql,
        #[cfg(feature = "sea-orm")]
        SeaOrmAdapter.into(),
    ] {
        let tx = db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .await
            .unwrap();
        assert!(adapter.credential(&tx, "u").await.is_err());
        tx.execute("UPDATE account SET password='fixture'", ())
            .await
            .unwrap();
        assert!(
            adapter
                .one(&tx.auth_connection(), Credential("u"), |r| r
                    .text("wrongColumn"))
                .await
                .is_err()
        );
        assert!(
            adapter
                .one(&tx.auth_connection(), Credential("u"), |_| Ok(()))
                .await
                .is_err()
        );
        assert!(
            adapter
                .credential(&tx, "x' OR 1=1 --")
                .await
                .unwrap()
                .is_none()
        );
        assert_eq!(
            adapter.credential(&tx, "u").await.unwrap().as_deref(),
            Some("fixture")
        );
        tx.execute("INSERT INTO account SELECT * FROM account", ())
            .await
            .unwrap();
        assert!(adapter.credential(&tx, "u").await.is_err());
        // Even an empty selector stays a bound equality in both compilers.
        assert_eq!(
            adapter
                .execute(&tx.auth_connection(), Logout(""))
                .await
                .unwrap(),
            0
        );
        assert_eq!(
            adapter
                .execute(&tx.auth_connection(), Logout("digest"))
                .await
                .unwrap(),
            1
        );
        tx.rollback().await.unwrap();
    }
    assert!(Adapter::LibSql.credential(&db, "u").await.is_err());
    assert_eq!(
        Adapter::LibSql
            .execute(&db.auth_connection(), Logout("digest"))
            .await
            .unwrap(),
        1
    );
}
