use crate::storage::Row;
use libsql::{Error, Result, Value};

// Named, ordered projections. Reject mismatches before converting a value.
pub(crate) struct Fields {
    row: Row,
    index: i32,
}

impl Fields {
    pub(crate) fn new(row: Row) -> Self {
        Self { row, index: 0 }
    }

    fn take(&mut self, name: &str) -> Result<Value> {
        if self.index >= self.row.column_count() || self.row.column_name(self.index) != Some(name) {
            return Err(Error::InvalidColumnName(name.into()));
        }
        let v = self.row.get_value(self.index)?;
        self.index += 1;
        Ok(v)
    }
    pub(crate) fn end(self) -> Result<()> {
        if self.index != self.row.column_count() {
            return Err(Error::InvalidColumnIndex);
        }
        Ok(())
    }
    pub(crate) fn optional_text(&mut self, name: &str) -> Result<Option<String>> {
        match self.take(name)? {
            Value::Text(v) => Ok(Some(v)),
            Value::Null => Ok(None),
            _ => Err(Error::InvalidColumnType),
        }
    }
    pub(crate) fn text(&mut self, name: &str) -> Result<String> {
        self.optional_text(name)?.ok_or(Error::NullValue)
    }
    pub(crate) fn flag(&mut self, name: &str) -> Result<bool> {
        match self.take(name)? {
            Value::Integer(0) => Ok(false),
            Value::Integer(1) => Ok(true),
            _ => Err(Error::InvalidColumnType),
        }
    }
    pub(crate) fn optional_ms(&mut self, name: &str) -> Result<Option<i64>> {
        match self.take(name)? {
            Value::Null => Ok(None),
            Value::Integer(v) if chrono::DateTime::from_timestamp_millis(v).is_some() => {
                Ok(Some(v))
            }
            _ => Err(Error::InvalidColumnType),
        }
    }
    pub(crate) fn ms(&mut self, name: &str) -> Result<i64> {
        self.optional_ms(name)?.ok_or(Error::NullValue)
    }
}
