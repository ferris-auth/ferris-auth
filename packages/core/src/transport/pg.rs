use super::{Backend, Connection, Rows, error};
use libsql::Result;
use sea_orm::{ConnectionTrait, DbBackend, Statement};
use std::sync::atomic::{AtomicBool, Ordering};

// Any failed or cancelled operation invalidates commit, even if the
// server would report a successful COMMIT that actually rolled back.
struct Guard<'a>(Option<&'a AtomicBool>);
impl Drop for Guard<'_> {
    fn drop(&mut self) {
        if let Some(failed) = self.0 {
            failed.store(true, Ordering::Release)
        }
    }
}
impl Connection {
    fn guard(&self, s: &Statement) -> Result<Guard<'_>> {
        if s.db_backend != DbBackend::Postgres {
            return self.reject();
        }
        match &self.0 {
            Backend::Pg(_) => Ok(Guard(None)),
            Backend::PgTx(_, failed) if !failed.load(Ordering::Acquire) => Ok(Guard(Some(failed))),
            _ => Err(error()),
        }
    }
    pub async fn query_pg(&self, s: Statement) -> Result<Rows> {
        let mut guard = self.guard(&s)?;
        let rows = match &self.0 {
            Backend::Pg(db) => db.query_all_raw(s).await,
            Backend::PgTx(tx, _) => tx.query_all_raw(s).await,
            _ => return Err(error()),
        }
        .map_err(|_| error())?;
        let out = Rows::postgres(rows)?;
        guard.0 = None;
        Ok(out)
    }
    pub async fn execute_pg(&self, s: Statement) -> Result<u64> {
        let mut guard = self.guard(&s)?;
        let result = match &self.0 {
            Backend::Pg(db) => db.execute_raw(s).await,
            Backend::PgTx(tx, _) => tx.execute_raw(s).await,
            _ => return Err(error()),
        }
        .map_err(|_| error())?;
        guard.0 = None;
        Ok(result.rows_affected())
    }
}
