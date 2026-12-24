//! Synthetic inputs only. Print actual production statements and typed binds.
use auth_core::storage::{NewSession, Operation::*};
use ferris_auth_sea_orm_adapter::SeaOrmAdapter;
use sea_orm::{DbBackend, Statement, Value};
use serde_json::{Value as Json, json};

fn emit(dialect: &str, name: &str, statement: Statement) {
    let values = statement.values.unwrap().0;
    let (types, params): (Vec<&str>, Vec<Json>) = values
        .into_iter()
        .map(|v| match v {
            Value::String(v) => ("text", json!(v)),
            Value::Bool(v) => ("bool", json!(v)),
            Value::BigInt(v) => ("i64", json!(v)),
            Value::BigUnsigned(Some(v)) => ("i64", json!(i64::try_from(v).unwrap())),
            _ => panic!("unmapped fixture bind"),
        })
        .unzip();
    println!(
        "{}",
        json!({"dialect":dialect,"name":name,"sql":statement.sql,"types":types,"params":params})
    );
}

fn main() {
    let user = "00000000-0000-7000-8000-000000000001";
    let organization = "00000000-0000-7000-8000-000000000002";
    let id = "00000000-0000-7000-8000-000000000003";
    let now = 1_800_000_000_000;
    for (dialect, db) in [
        ("sqlite", DbBackend::Sqlite),
        ("postgres", DbBackend::Postgres),
        ("mysql", DbBackend::MySql),
    ] {
        for (name, stmt) in [
            ("login", Login(true, "fixture", now)),
            ("by_id", ById(true, user, now)),
            ("credential", Credential(user)),
            ("preferred", Preferred(user)),
            ("expire", Expire(now, Some("prior-digest"))),
            (
                "issue",
                Issue(
                    true,
                    NewSession {
                        id,
                        user,
                        digest: "fixture-digest",
                        expires: now + 60_000,
                        agent: None,
                        now,
                        organization,
                        mfa: false,
                    },
                ),
            ),
            ("lookup", Lookup(true, "fixture-digest", now)),
            (
                "password",
                Password {
                    user,
                    keep: id,
                    old: "old-fixture",
                    new: "new-fixture",
                    now,
                },
            ),
            ("revoke_others", RevokeOthers(user, id)),
            ("logout", Logout("fixture-digest")),
        ] {
            emit(dialect, name, SeaOrmAdapter.statement(db, stmt))
        }
    }
}
