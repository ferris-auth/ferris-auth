#![cfg(feature = "sea-orm")]
use auth_core::storage::{Operation, org::Op};
use auth_sea_orm::SeaOrmAdapter;

#[tokio::test]
async fn only_unique_conflicts_are_noops() {
    let db = libsql::Builder::new_local(":memory:")
        .build()
        .await
        .unwrap()
        .connect()
        .unwrap();
    db.execute_batch(
        "PRAGMA foreign_keys=ON;
         CREATE TABLE team(id TEXT PRIMARY KEY);
         CREATE TABLE user(id TEXT PRIMARY KEY);
         CREATE TABLE teamMember(
           id TEXT PRIMARY KEY,teamId TEXT NOT NULL REFERENCES team(id),
           userId TEXT NOT NULL REFERENCES user(id),
           membershipKey TEXT NOT NULL UNIQUE,createdAt INTEGER,
           UNIQUE(teamId,userId));
         INSERT INTO team VALUES('t');
         INSERT INTO user VALUES('u');",
    )
    .await
    .unwrap();
    let add = |id, team, user, key| {
        let op = Op::Add(id, team, user, key, 42);
        let (sql, args) = SeaOrmAdapter.libsql(Operation::Org(op)).unwrap();
        let conn = &db;
        async move { conn.execute(&sql, args).await }
    };
    assert_eq!(add("one", "t", "u", "pair").await.unwrap(), 1);
    assert_eq!(add("two", "t", "u", "pair").await.unwrap(), 0);
    assert!(add("three", "missing", "u", "bad-team").await.is_err());
    assert!(add("four", "t", "missing", "bad-user").await.is_err());
    let mut rows = db.query("SELECT id FROM teamMember", ()).await.unwrap();
    assert_eq!(
        rows.next()
            .await
            .unwrap()
            .unwrap()
            .get::<String>(0)
            .unwrap(),
        "one"
    );
    assert!(rows.next().await.unwrap().is_none());
}
