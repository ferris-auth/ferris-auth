//! Bind only values used by the auth entities. Never interpolate SQL or
//! open another connection (Transaction dereferences to its own Connection).
use libsql::{Error, Result, Value};
use sea_orm::{DbBackend, Statement, Value as Bind};

fn value(v: Bind) -> Result<Value> {
    Ok(match v {
        Bind::String(Some(x)) => Value::Text(x),
        Bind::Bool(Some(x)) => Value::Integer(i64::from(x)),
        Bind::BigInt(Some(x)) => Value::Integer(x),
        Bind::BigUnsigned(Some(x)) => {
            Value::Integer(i64::try_from(x).map_err(|_| Error::InvalidColumnType)?)
        }
        Bind::Bytes(Some(bytes)) => Value::Blob(bytes),
        Bind::Bytes(None) | Bind::String(None) | Bind::Bool(None) | Bind::BigInt(None) => {
            Value::Null
        }
        _ => return Err(Error::InvalidColumnType),
    })
}

pub(super) fn parts(stmt: Statement) -> Result<(String, Vec<Value>)> {
    if stmt.db_backend != DbBackend::Sqlite {
        return Err(Error::Misuse("Expected a SQLite statement".into()));
    }
    let args = stmt
        .values
        .into_iter()
        .flat_map(|v| v.0)
        .map(value)
        .collect::<Result<_>>()?;
    Ok((stmt.sql, args))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_lossy_or_unsupported_binds() {
        assert!(value(Bind::BigUnsigned(Some(u64::MAX))).is_err());
        assert!(value(Bind::Double(Some(1.5))).is_err());
        assert!(matches!(value(Bind::String(None)), Ok(Value::Null)));
        assert!(matches!(
            value(Bind::Bool(Some(true))),
            Ok(Value::Integer(1))
        ));
        assert!(
            parts(super::super::queries::logout(
                DbBackend::Postgres,
                "fixture"
            ))
            .is_err()
        );
    }
}
