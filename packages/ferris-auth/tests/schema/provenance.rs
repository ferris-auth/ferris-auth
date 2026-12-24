fn expected<'a>(profile: &str, snapshot: &'a str) -> Vec<&'a str> {
    if profile.split_whitespace().any(|p| p == "api-key") {
        snapshot.lines().collect()
    } else {
        Vec::new()
    }
}

pub(super) async fn sqlite(conn: &libsql::Connection, profile: &str) {
    let mut rows = conn
        .query(include_str!("sqlite-key-provenance.sql"), ())
        .await
        .unwrap();
    let mut actual = Vec::new();
    while let Some(row) = rows.next().await.unwrap() {
        actual.push(row.get::<String>(0).unwrap());
    }
    assert_eq!(
        actual,
        expected(profile, include_str!("sqlite-key-provenance.txt"))
    );
}

#[cfg(feature = "postgres")]
pub(super) async fn postgres(db: &ferris_auth::Postgres, profile: &str) {
    use sea_orm::{DbBackend, Statement};
    let statement = Statement::from_string(
        DbBackend::Postgres,
        include_str!("postgres-key-provenance.sql"),
    );
    let conn = db.connection().unwrap();
    let mut rows = conn.query_pg(statement).await.unwrap();
    let mut actual = Vec::new();
    while let Some(row) = rows.next().await.unwrap() {
        actual.push(row.get::<String>(0).unwrap());
    }
    assert_eq!(
        actual,
        expected(profile, include_str!("postgres-key-provenance.txt"))
    );
}
