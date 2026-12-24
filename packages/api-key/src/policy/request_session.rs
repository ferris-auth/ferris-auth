use super::*;
use crate::connection::Connection;

impl KeyPolicy {
    /// Verify a user-owned key for one workspace read and project on the
    /// same transaction. The callback never receives the presented key.
    pub async fn with_verified_user_key<T>(
        self,
        compile: impl Compiler,
        db: &impl Source,
        raw: &str,
        org: &str,
        project: impl AsyncFnOnce(&Connection, Value) -> Result<T>,
    ) -> Result<T> {
        let tx = db
            .auth_connection()
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .await?;
        let key = verify::consume(
            Store(&tx, compile),
            raw,
            "user",
            org,
            "workspace",
            "read",
            self,
            &mut None,
        )
        .await;
        let result = match key {
            Ok(value) => project(&tx, value).await,
            Err(error) if error.code == "KEY_EXPIRED" => {
                tx.commit().await?;
                return Err(error);
            }
            Err(error) => Err(error),
        };
        if result.is_ok() {
            tx.commit().await?;
        } else {
            tx.rollback().await?;
        }
        result
    }
}
