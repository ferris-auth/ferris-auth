use ferris_auth::{Builder, Config, plugins::*};
#[path = "schema/contract.rs"]
mod contract;
#[path = "schema/profiles.rs"]
mod profiles;
#[path = "schema/provenance.rs"]
mod provenance;
use contract::*;
use profiles::*;

#[tokio::test]
async fn installed_profiles_match_upstream() {
    for &p in PROFILES {
        let dir = tempfile::tempdir().unwrap();
        let db = std::sync::Arc::new(
            libsql::Builder::new_local(dir.path().join("auth.db"))
                .build()
                .await
                .unwrap(),
        );
        let (b, c) = profile(p);
        let _app = b.build(db.clone(), c).await.unwrap();
        let conn = db.connect().unwrap();
        let rows = sqlite(&conn).await;
        provenance::sqlite(&conn, p).await;
        catalog(p, false, &state(p), rows);
    }
}

#[cfg(feature = "postgres")]
#[tokio::test]
#[ignore = "requires disposable empty profile databases in TEST_PG"]
async fn postgres_profiles_match_upstream() {
    use sea_orm::{DbBackend, Statement};
    let dir = std::env::var("TEST_PG").unwrap();
    assert!(
        dir.starts_with('/')
            && dir
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"/._-".contains(&b))
    );
    for (index, &p) in PROFILES.iter().enumerate() {
        let url =
            format!("postgres://postgres@localhost/profile_{index}?host={dir}&sslmode=disable");
        let db = ferris_auth::Postgres::connect(&url, 1).await.unwrap();
        let (b, c) = profile(p);
        let _app = b.build_postgres(&db, c).await.unwrap();
        let stmt = Statement::from_string(DbBackend::Postgres, include_str!("schema/postgres.sql"));
        let mut data = db.connection().unwrap().query_pg(stmt).await.unwrap();
        let mut rows = Vec::new();
        while let Some(r) = data.next().await.unwrap() {
            rows.push(
                (0..5)
                    .map(|i| r.get::<String>(i).unwrap())
                    .collect::<Vec<_>>()
                    .join(" "),
            )
        }
        catalog(p, true, &state(p), rows);
        provenance::postgres(&db, p).await;
    }
}

#[path = "schema/teams.rs"]
mod teams;

#[tokio::test]
async fn native_profile_matches_migrated_sqlite_catalog() {
    let dir = tempfile::tempdir().unwrap();
    let db = std::sync::Arc::new(
        libsql::Builder::new_local(dir.path().join("native.db"))
            .build()
            .await
            .unwrap(),
    );
    let (minimal, c) = profile(STRICT);
    assert!(minimal.build_native_sqlite(db.clone(), c).await.is_err());
    let (builder, c) = profile(FULL);
    let _router = builder.build_native_sqlite(db.clone(), c).await.unwrap();
    let conn = db.connect().unwrap();
    let mut rows = conn
        .query(include_str!("schema/catalog.sql"), ())
        .await
        .unwrap();
    let mut got = String::new();
    while let Some(r) = rows.next().await.unwrap() {
        got.push_str(&r.get::<String>(0).unwrap());
        got.push('\n');
    }
    let expected = concat!(
        include_str!("schema/sqlite-C.txt"),
        include_str!("schema/sqlite-F.txt"),
        include_str!("schema/sqlite-I.txt"),
        include_str!("schema/sqlite-O.txt")
    );
    assert_eq!(got, expected);
    provenance::sqlite(&conn, FULL).await;
}
