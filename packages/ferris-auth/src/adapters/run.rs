use super::{Adapter, Operation};
use crate::storage::{Connection, Rows};
use libsql::{Error, Result};
impl Adapter {
    pub(crate) async fn query(self, db: &Connection, op: Operation<'_>) -> Result<Rows> {
        #[cfg(feature = "postgres")]
        if db.is_postgres() {
            return db.query_pg(self.postgres(op)?).await;
        }
        let (sql, args) = self.parts(op)?;
        #[cfg(feature = "postgres")]
        return db.sqlite()?.query(&sql, args).await.map(Rows::libsql);
        #[cfg(not(feature = "postgres"))]
        db.query(&sql, args).await
    }

    pub(crate) async fn execute(self, db: &Connection, stmt: Operation<'_>) -> Result<u64> {
        #[cfg(feature = "postgres")]
        if db.is_postgres() {
            return db.execute_pg(self.postgres(stmt)?).await;
        }
        let (sql, args) = self.parts(stmt)?;
        #[cfg(feature = "postgres")]
        return db.sqlite()?.execute(&sql, args).await;
        #[cfg(not(feature = "postgres"))]
        db.execute(&sql, args).await
    }

    pub(crate) async fn one<T>(
        self,
        db: &Connection,
        stmt: Operation<'_>,
        decode: impl FnOnce(&mut super::Fields) -> Result<T>,
    ) -> Result<Option<T>> {
        let mut rows = self.query(db, stmt).await?;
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
