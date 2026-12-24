use super::{Decode, error, values::Cell};
use libsql::{Result, Value};
use sea_orm::QueryResult;
use std::collections::HashSet;

pub struct Rows(Source);
enum Source {
    Local(libsql::Rows),
    Pg(std::vec::IntoIter<Row>),
}
impl Rows {
    pub fn libsql(rows: libsql::Rows) -> Self {
        Self(Source::Local(rows))
    }
    pub(super) fn postgres(rows: Vec<QueryResult>) -> Result<Self> {
        let rows = rows
            .iter()
            .map(|row| Row::new(row.column_names(), |i| Cell::postgres(row, i)))
            .collect::<Result<Vec<_>>>()?;
        Ok(Self(Source::Pg(rows.into_iter())))
    }
    pub async fn next(&mut self) -> Result<Option<Row>> {
        match &mut self.0 {
            Source::Pg(rows) => Ok(rows.next()),
            Source::Local(rows) => {
                let Some(row) = rows.next().await.map_err(|_| error())? else {
                    return Ok(None);
                };
                let names = (0..row.column_count())
                    .map(|i| row.column_name(i).map(str::to_owned).ok_or_else(error))
                    .collect::<Result<Vec<_>>>()?;
                Row::new(names, |i| {
                    Cell::local(row.get_value(i as i32).map_err(|_| error())?)
                })
                .map(Some)
            }
        }
    }
}
pub struct Row(Vec<(String, Cell)>);
impl Row {
    fn new(names: Vec<String>, read: impl Fn(usize) -> Result<Cell>) -> Result<Self> {
        let mut seen = HashSet::new();
        if names.len() > i32::MAX as usize || names.iter().any(|name| !seen.insert(name)) {
            return Err(error());
        }
        names
            .into_iter()
            .enumerate()
            .map(|(i, name)| Ok((name, read(i)?)))
            .collect::<Result<_>>()
            .map(Self)
    }
    pub fn column_count(&self) -> i32 {
        self.0.len() as i32
    }
    pub fn column_name(&self, i: i32) -> Option<&str> {
        self.0.get(usize::try_from(i).ok()?).map(|p| p.0.as_str())
    }
    pub(super) fn cell(&self, i: i32) -> Result<&Cell> {
        self.0
            .get(usize::try_from(i).map_err(|_| error())?)
            .map(|p| &p.1)
            .ok_or_else(error)
    }
    pub fn get_value(&self, i: i32) -> Result<Value> {
        Ok(self.cell(i)?.1.clone())
    }
    pub fn get<T: Decode>(&self, i: i32) -> Result<T> {
        T::decode(self, i)
    }
}
