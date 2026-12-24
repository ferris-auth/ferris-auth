use super::*;
use sea_orm::{DbBackend, Statement, Value};
#[test]
fn blob_and_typed_null_are_distinct() {
    let stmt = Statement::from_sql_and_values(
        DbBackend::Sqlite,
        "SELECT ?,?,?",
        [
            Value::Bytes(Some(vec![0, 255, 1])),
            Value::Bytes(Some(vec![])),
            Value::Bytes(None),
        ],
    );
    let (_, params) = bind::parts(stmt).unwrap();
    assert!(matches!(params.as_slice(),
        [libsql::Value::Blob(a),libsql::Value::Blob(b),libsql::Value::Null] if a==&[0,255,1] && b.is_empty()));
}
