use super::*;
use libsql::Value as V;
#[test]
fn charge_is_guarded_and_repeat_binds_are_binary() {
    let stmt = build(
        DbBackend::Sqlite,
        Charge {
            bucket: &[0, 255],
            at: 600,
            since: 100,
            cap: 3,
        },
    );
    let (sql, args) = crate::bind::parts(stmt).unwrap();
    assert!(sql.contains("INSERT") && sql.contains("SELECT") && sql.contains("COUNT"));
    let blob = V::Blob(vec![0, 255]);
    assert_eq!(
        args,
        [
            blob.clone(),
            V::Integer(600),
            blob,
            V::Integer(100),
            V::Integer(3)
        ]
    );
}
#[test]
fn lookup_preserves_eligibility_and_number_binding() {
    for db in [DbBackend::Sqlite, DbBackend::MySql, DbBackend::Postgres] {
        let stmt = build(db, Eligible("fixture"));
        assert!(!stmt.sql.contains("fixture"));
        for guard in [
            "phoneNumberVerified",
            "banned",
            "twoFactorEnabled",
            "member",
            "IS NULL",
            "EXISTS",
        ] {
            assert!(stmt.sql.contains(guard));
        }
        assert!(build(db, Now).sql.contains("CAST"));
    }
}
