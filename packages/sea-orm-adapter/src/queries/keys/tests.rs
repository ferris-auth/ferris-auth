use super::*;
use auth_core::storage::org;
use sea_orm::Value;

#[test]
fn scoped_binds_and_dialects() {
    for db in [DbBackend::Postgres, DbBackend::MySql, DbBackend::Sqlite] {
        let probe = "bound ' ? $1";
        let actor = super::super::org::build(db, org::Op::Actor(probe, 42));
        assert!(!actor.sql.contains(probe));
        let args = actor.values.unwrap().0;
        assert_eq!(args[0], Value::String(Some(probe.into())));
        assert_eq!(
            args[1..3],
            [Value::BigInt(Some(42)), Value::BigInt(Some(42))]
        );

        let check = build(db, Op::Check(probe, "user", "org"));
        assert!(!check.sql.contains(probe));
        for field in [
            "key_scope",
            "organizationId",
            "rateLimitTimeWindow",
            "refillAmount",
        ] {
            assert!(check.sql.contains(field));
        }
        assert_eq!(check.sql.contains("typeof"), db == DbBackend::Sqlite);
        let args = check.values.unwrap().0;
        assert_eq!(args[0], Value::String(Some(probe.into())));
        assert_eq!(args[1], Value::String(Some("user".into())));
        assert_eq!(args[2], Value::String(Some("org".into())));
        assert_eq!(args[3], Value::Bool(Some(false)));

        let debit = build(
            db,
            Op::Debit {
                next: 2,
                now: 500,
                id: probe,
                prior: 1,
                remaining: Some(3),
            },
        );
        assert!(!debit.sql.contains(probe));
        let args = debit.values.unwrap().0;
        assert_eq!(args[4], Value::String(Some(probe.into())));
        assert_eq!(args[5], Value::BigInt(Some(1)));
        assert_eq!(args[6], Value::BigInt(Some(3)));
        assert_eq!(args[7], Value::Bool(Some(true)));

        let add = super::super::org::build(db, org::Op::Add("id", "team", "user", probe, 123));
        assert!(!add.sql.contains(probe));
        assert!(!add.sql.contains("IGNORE"));
        let sql = add.sql.split_whitespace().collect::<Vec<_>>().join(" ");
        if db == DbBackend::MySql {
            assert!(sql.ends_with("ON DUPLICATE KEY UPDATE `id` = `id`"));
        } else {
            assert!(sql.ends_with("ON CONFLICT DO NOTHING"), "{sql}");
        }
        assert_eq!(add.values.unwrap().0[3], Value::String(Some(probe.into())));
    }
}
