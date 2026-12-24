use super::{Backend, Connection, error};
use libsql::{Result, TransactionBehavior};
use sea_orm::{AccessMode, IsolationLevel, TransactionTrait};
use std::sync::atomic::AtomicBool;

pub struct Transaction(Connection);
impl std::ops::Deref for Transaction {
    type Target = Connection;
    fn deref(&self) -> &Connection {
        &self.0
    }
}
impl Connection {
    pub async fn transaction(&self) -> Result<Transaction> {
        self.transaction_with_behavior(TransactionBehavior::Deferred)
            .await
    }
    pub async fn transaction_with_behavior(&self, b: TransactionBehavior) -> Result<Transaction> {
        let backend = match &self.0 {
            Backend::Local(c) => {
                Backend::LocalTx(c.transaction_with_behavior(b).await.map_err(|_| error())?)
            }
            Backend::Pg(db) => {
                let mode = match b {
                    TransactionBehavior::ReadOnly => AccessMode::ReadOnly,
                    _ => AccessMode::ReadWrite,
                };
                let tx = db
                    .begin_with_config(Some(IsolationLevel::Serializable), Some(mode))
                    .await
                    .map_err(|_| error())?;
                Backend::PgTx(tx, AtomicBool::new(false))
            }
            _ => return self.reject(),
        };
        Ok(Transaction(Connection(backend)))
    }
}
impl Transaction {
    pub async fn commit(self) -> Result<()> {
        match self.0.0 {
            Backend::LocalTx(tx) => tx.commit().await.map_err(|_| error()),
            Backend::PgTx(tx, failed) => {
                if failed.into_inner() {
                    let _ = tx.rollback().await;
                    return Err(error());
                }
                tx.commit().await.map_err(|_| error())
            }
            _ => Err(error()),
        }
    }
    pub async fn rollback(self) -> Result<()> {
        match self.0.0 {
            Backend::LocalTx(tx) => tx.rollback().await.map_err(|_| error()),
            Backend::PgTx(tx, _) => tx.rollback().await.map_err(|_| error()),
            _ => Err(error()),
        }
    }
}
