use super::*;
use libsql::Value as V;

#[test]
fn enrollment_keeps_blob_and_verification_guard() {
    for db in [DbBackend::Sqlite, DbBackend::Postgres] {
        let stmt = build(
            db,
            Enroll {
                id: "factor",
                user: "person",
                secret: &[0, 255],
                codes: "fixture",
            },
        );
        assert!(stmt.sql.contains("ON CONFLICT"));
        let guard = r#""twoFactor"."verified" = "#;
        assert!(stmt.sql.ends_with(&format!(
            "{guard}{}",
            if db == DbBackend::Postgres { "$5" } else { "?" }
        )));
        assert_eq!(
            stmt.values.as_ref().unwrap().0.last().cloned().unwrap(),
            sea_orm::Value::Bool(Some(false))
        );
        assert!(!stmt.sql.contains("fixture"));
        if db == DbBackend::Sqlite {
            let (_, args) = crate::bind::parts(stmt).unwrap();
            assert_eq!(
                args,
                [
                    V::Text("person".into()),
                    V::Text("factor".into()),
                    V::Text("person".into()),
                    V::Blob(vec![0, 255]),
                    V::Text("fixture".into()),
                    V::Integer(0),
                    V::Integer(0),
                    V::Text("person".into()),
                    V::Integer(0)
                ]
            );
        }
    }
}
#[test]
fn pending_requires_live_session_and_unlocked_factor() {
    for db in [DbBackend::Sqlite, DbBackend::Postgres] {
        let q = build(db, Load("person", 500, Some("fixture")));
        for guard in [
            "lockedUntil",
            "pendingUntil",
            "pendingSession",
            "eligible_session",
            "allowedFrom",
            "expiresAt",
        ] {
            assert!(q.sql.contains(guard));
        }
        assert!(!q.sql.contains("fixture"));
        let verified = build(db, Load("person", 500, None));
        assert!(verified.sql.contains("verified") && !verified.sql.contains("pendingSession"));
    }
}
