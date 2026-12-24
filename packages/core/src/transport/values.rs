use super::error;
use libsql::{Result, Value};
use sea_orm::{
    QueryResult,
    sqlx::{Column, Row, TypeInfo},
};

#[derive(PartialEq)]
pub(super) enum Kind {
    Integer,
    Text,
    Blob,
    Untyped,
}
pub(super) struct Cell(pub Kind, pub Value);

impl Cell {
    pub fn postgres(row: &QueryResult, i: usize) -> Result<Self> {
        let col = row
            .try_as_pg_row()
            .and_then(|r| r.columns().get(i))
            .ok_or_else(error)?;
        macro_rules! read {
            ($ty:ty,$kind:ident) => {
                Self(
                    Kind::$kind,
                    row.try_get_by_index::<Option<$ty>>(i)
                        .map_err(|_| error())?
                        .map(|v| Value::$kind(v.into()))
                        .unwrap_or(Value::Null),
                )
            };
        }
        Ok(match col.type_info().name() {
            "TEXT" | "VARCHAR" | "BPCHAR" => read!(String, Text),
            "BYTEA" => read!(Vec<u8>, Blob),
            "INT2" => read!(i16, Integer),
            "INT4" => read!(i32, Integer),
            "INT8" => read!(i64, Integer),
            "BOOL" => read!(bool, Integer),
            _ => return Err(error()),
        })
    }
    pub fn local(v: Value) -> Result<Self> {
        let k = match &v {
            Value::Text(_) => Kind::Text,
            Value::Blob(_) => Kind::Blob,
            Value::Integer(_) => Kind::Integer,
            Value::Null => Kind::Untyped,
            _ => return Err(error()),
        };
        Ok(Self(k, v))
    }
}

pub trait Decode: Sized {
    #[doc(hidden)]
    fn decode(row: &super::Row, i: i32) -> Result<Self>;
}
macro_rules! decode {
    ($ty:ty,$kind:ident) => {
        impl Decode for Option<$ty> {
            fn decode(row: &super::Row, i: i32) -> Result<Self> {
                let Cell(k, v) = row.cell(i)?;
                match v {
                    Value::$kind(v) => Ok(Some(v.clone())),
                    Value::Null if matches!(k, Kind::Untyped | Kind::$kind) => Ok(None),
                    _ => Err(error()),
                }
            }
        }
        impl Decode for $ty {
            fn decode(row: &super::Row, i: i32) -> Result<Self> {
                Option::<Self>::decode(row, i)?.ok_or_else(error)
            }
        }
    };
}
decode!(String, Text);
decode!(i64, Integer);
decode!(Vec<u8>, Blob);
