use super::*;
use auth_core::storage::{NewSession, Operation::*};
use sea_orm::Value;

#[test]
fn guard_and_bind_types_on_three_backends() {
    let sentinel = "bound ' ? $1";
    for db in [DbBackend::Postgres, DbBackend::MySql, DbBackend::Sqlite] {
        let statement = SeaOrmAdapter.statement(db, Login(true, sentinel, 1_800_000_000_000));
        assert!(statement.sql.contains(if db == DbBackend::MySql {
            "`user`.`username`"
        } else {
            "\"user\".\"username\""
        }));
        assert!(statement.sql.contains("human_member"));
        assert!(!statement.sql.contains(sentinel));
        assert!(
            statement
                .sql
                .contains(if db == DbBackend::Postgres { "$6" } else { "?" })
        );
        let binds = statement.values.unwrap().0;
        assert_eq!(binds[5], Value::String(Some(sentinel.into())));
        assert_eq!(binds[3], Value::Bool(Some(false)));
        assert_eq!(binds[4], Value::BigInt(Some(1_800_000_000_000)));

        let insert = SeaOrmAdapter.statement(
            db,
            Issue(
                true,
                NewSession {
                    id: "a",
                    user: "b",
                    digest: sentinel,
                    expires: 2,
                    agent: None,
                    now: 1,
                    organization: "org",
                    mfa: true,
                },
            ),
        );
        assert!(insert.sql.contains("organizationId"));
        assert!(insert.sql.contains("twoFactorEnabled"));
        assert!(!insert.sql.contains(sentinel));
        let values = insert.values.unwrap().0;
        assert_eq!(values[3], Value::String(None));
        assert_eq!(values.last(), Some(&Value::Bool(Some(true))));
        let change = SeaOrmAdapter.statement(
            db,
            Password {
                user: "u",
                keep: "s",
                old: sentinel,
                new: "n",
                now: 5,
            },
        );
        assert!(!change.sql.contains(sentinel));
        assert!(change.sql.contains("eligible_session"));
    }
}
