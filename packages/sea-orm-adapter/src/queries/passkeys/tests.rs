use super::*;
use auth_core::storage::passkeys::Registration;
#[test]
fn registration_checks_session_and_cap_in_one_insert() {
    for db in [DbBackend::Sqlite, DbBackend::Postgres, DbBackend::MySql] {
        let stmt = build(
            db,
            Add(Registration {
                id: "id",
                user: "person",
                key: "fixture",
                credential: "credential",
                counter: 5,
                device: "singleDevice",
                backed: true,
                now: 600,
                session: "session-fixture",
            }),
        );
        for guard in [
            "INSERT",
            "eligible_session",
            "allowedFrom",
            "expiresAt",
            "COUNT",
        ] {
            assert!(stmt.sql.contains(guard));
        }
        assert!(!stmt.sql.contains("fixture"));
        let args = stmt.values.unwrap().0;
        assert_eq!(args[4], sea_orm::Value::BigInt(Some(5)));
        assert_eq!(args[6], sea_orm::Value::Bool(Some(true)));
        assert_eq!(
            args[10],
            sea_orm::Value::String(Some("session-fixture".into()))
        );
    }
}
#[test]
fn handle_is_consumed_atomically() {
    for db in [DbBackend::Sqlite, DbBackend::Postgres] {
        let stmt = build(db, Take("fixture", 100));
        assert!(stmt.sql.contains("DELETE") && stmt.sql.contains("RETURNING"));
        assert!(stmt.sql.contains("expiresAt") && !stmt.sql.contains("fixture"));
    }
}
