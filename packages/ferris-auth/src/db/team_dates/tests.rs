use super::*;
use crate::adapters::selected;
use auth_core::{Plugin, Registry};

fn profile() -> Registry {
    let mut profile = Registry::default();
    profile
        .register(Plugin::Organization { teams: true })
        .unwrap();
    profile
}

#[tokio::test]
async fn fresh_and_old_markers_keep_their_own_storage_layout() {
    let profile = profile();
    let legacy = super::super::plan::batches(&profile);
    let fresh = nullable_sqlite(&legacy);
    assert_ne!(schema_marker(&fresh), schema_marker(&legacy));
    let expected = [TeamDates::Legacy, TeamDates::Nullable];
    for (batches, want) in [(legacy.clone(), expected[0]), (fresh.clone(), expected[1])] {
        let dir = tempfile::tempdir().unwrap();
        let db = libsql::Builder::new_local(dir.path().join("auth.db"))
            .build()
            .await
            .unwrap();
        let adapter = selected();
        assert_eq!(
            super::super::install_batches(&db, batches.clone(), legacy.clone(), adapter, None)
                .await
                .unwrap(),
            want
        );
        assert_eq!(
            super::super::install(&db, &profile, adapter).await.unwrap(),
            want
        );
        let c = db.connect().unwrap();
        let row = c
            .query(
                "SELECT [notnull] FROM pragma_table_info('team') WHERE name='updatedAt'",
                (),
            )
            .await
            .unwrap()
            .next()
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            row.get::<i64>(0).unwrap(),
            i64::from(want == TeamDates::Legacy)
        );
        c.execute("INSERT INTO auth_schema(version) VALUES('unexpected')", ())
            .await
            .unwrap();
        assert!(super::super::install(&db, &profile, adapter).await.is_err());
    }
}

#[cfg(feature = "postgres")]
#[test]
fn postgres_plan_changes_only_the_team_date() {
    let legacy = vec![
        "CREATE TABLE team (\n \"updatedAt\" bigint NOT NULL,\n name text NOT NULL\n);".into(),
        "CREATE TABLE other (\n \"updatedAt\" bigint NOT NULL,\n id text\n);".into(),
    ];
    let fresh = nullable_postgres(&legacy);
    assert!(fresh[0].contains("\"updatedAt\" bigint,"));
    assert_eq!(fresh[1], legacy[1]);
    let versions = SchemaVersions::new(&fresh, &legacy);
    assert_eq!(
        versions.dates(&versions.fresh).unwrap(),
        TeamDates::Nullable
    );
    assert_eq!(versions.dates(&versions.legacy).unwrap(), TeamDates::Legacy);
    assert!(versions.dates("unrecognized").is_err());
}
