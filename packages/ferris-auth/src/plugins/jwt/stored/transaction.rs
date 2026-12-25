use super::*;
use crate::auth::now_millis;

impl StoredJwt {
    async fn load(&self, c: &Connection, mode: Mode) -> Option<Jwt> {
        let t = now_millis();
        let rows = self.rows(c, t).await?;
        let heads = rows.iter().filter(|r| !r.retired).count();
        if heads != 1 && !(rows.is_empty() && mode == Mode::Enroll) {
            return None;
        }
        let mut active = None;
        let mut retired = Vec::new();
        for mut r in rows {
            if r.created > t {
                return None;
            }
            if !r.retired {
                let end = r.expires.unwrap_or(i64::MAX);
                if mode != Mode::Rotate && end > t {
                    active = Some(r.key);
                    continue;
                }
                self.retire(c, &mut r, end.min(t)).await?;
            }
            let until = r
                .expires?
                .checked_add(i64::from(self.options.grace) * 1000)?;
            if until > t {
                retired.push((r.key, until));
            }
        }
        let key = match active {
            Some(k) => k,
            None => {
                let new = self.fresh(t)?;
                self.insert(c, &new).await?;
                new.key
            }
        };
        Some(Jwt::snapshot(self.options.clone(), key, retired))
    }
    pub(super) async fn run<T>(
        &self,
        db: &impl Source,
        mode: Mode,
        op: impl FnOnce(&Jwt) -> Option<T>,
    ) -> Option<T> {
        let c = db.auth_connection();
        // Enrollment is idempotent. Retry a racing writer with a fresh transaction.
        let attempts = if mode == Mode::Enroll { 4 } else { 1 };
        for attempt in 0..attempts {
            if attempt > 0 {
                tokio::time::sleep(std::time::Duration::from_millis(10 * attempt)).await;
            }
            let Ok(tx) = c
                .transaction_with_behavior(libsql::TransactionBehavior::Immediate)
                .await
            else {
                continue;
            };
            let Some(jwt) = self.load(&tx, mode).await else {
                tx.rollback().await.ok()?;
                continue;
            };
            if tx.commit().await.is_ok() {
                return op(&jwt);
            }
        }
        None
    }
}
