use super::*;
use auth_core::storage::passkeys::Op;
use auth_passkey::host::{Row, Storage};

struct Record(crate::storage::Row);
impl Row for Record {
    fn text(&self, i: i32) -> AuthResult<Option<String>> {
        self.0.get(i).map_err(unavailable)
    }
    fn number(&self, i: i32) -> AuthResult<Option<i64>> {
        self.0.get(i).map_err(unavailable)
    }
}
impl Storage for Auth {
    type Db = Connection;
    type Tx = crate::storage::Transaction;

    fn connect(&self) -> AuthResult<Connection> {
        self.database.connect().map_err(unavailable)
    }
    async fn begin(&self, db: &Connection, write: bool) -> AuthResult<Self::Tx> {
        if write {
            db.transaction_with_behavior(libsql::TransactionBehavior::Immediate)
                .await
                .map_err(unavailable)
        } else {
            db.transaction().await.map_err(unavailable)
        }
    }
    async fn end(&self, tx: Self::Tx, commit: bool) -> AuthResult<()> {
        if commit {
            tx.commit().await
        } else {
            tx.rollback().await
        }
        .map_err(unavailable)
    }
    async fn read<T: Send>(
        &self,
        db: &Connection,
        op: Op<'_>,
        decode: fn(&dyn Row) -> AuthResult<T>,
    ) -> AuthResult<Vec<T>> {
        let mut rows = self
            .adapter
            .query(db, Operation::Passkeys(op))
            .await
            .map_err(unavailable)?;
        let mut items = Vec::new();
        while let Some(row) = rows.next().await.map_err(unavailable)? {
            items.push(decode(&Record(row))?);
        }
        Ok(items)
    }
    async fn write(&self, db: &Connection, op: Op<'_>) -> AuthResult<u64> {
        self.adapter
            .execute(db, Operation::Passkeys(op))
            .await
            .map_err(unavailable)
    }
}

impl From<SessionResponse> for Principal {
    fn from(s: SessionResponse) -> Self {
        Self {
            id: s.user.id,
            session: s.session.id,
            username: s.user.username,
            name: s.user.name,
        }
    }
}
