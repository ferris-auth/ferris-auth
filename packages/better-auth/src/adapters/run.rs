use super::{Adapter, Operation};
use libsql::{Connection, Error, Result};
impl Adapter {
    pub(crate) async fn query(self, db: &Connection, op: Operation<'_>) -> Result<libsql::Rows> {
        let (sql, args) = self.parts(op)?;
        db.query(&sql, args).await
    }

    pub(crate) async fn execute(self, db: &Connection, stmt: Operation<'_>) -> Result<u64> {
        let (sql, args) = self.parts(stmt)?;
        db.execute(&sql, args).await
    }

    pub(crate) async fn one<T>(
        self,
        db: &Connection,
        stmt: Operation<'_>,
        decode: impl FnOnce(&mut super::Fields) -> Result<T>,
    ) -> Result<Option<T>> {
        let (sql, args) = self.parts(stmt)?;
        let mut rows = db.query(&sql, args).await?;
        let Some(row) = rows.next().await? else {
            return Ok(None);
        };
        // Local libSQL rows borrow statement state. Decode before advancing.
        let mut fields = super::Fields::new(row);
        let first = decode(&mut fields)?;
        fields.end()?;
        if rows.next().await?.is_some() {
            return Err(Error::Misuse("Ambiguous identity".into()));
        }
        Ok(Some(first))
    }
}
