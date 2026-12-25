use super::*;
mod usage;
mod response;
mod request_session;

/// Trusted server policy. Every extension is off by default.
#[derive(Default, Clone, Copy)]
pub struct KeyPolicy {
    pub metadata: bool,
    pub refill: bool,
    pub user_sessions: bool,
}

/// Supplied by the host, never deserialized from a browser request.
#[derive(Default)]
pub struct Issuance {
    pub remaining: Option<u32>,
    /// Units per interval and interval in milliseconds.
    pub refill: Option<(u32, u32)>,
    pub metadata: Option<Value>,
}

impl KeyPolicy {
    pub async fn issue(
        self,
        compile: impl Compiler,
        db: &impl Source,
        session: &str,
        input: Value,
        settings: Issuance,
    ) -> Result<Value> {
        self.run(
            compile,
            db,
            session,
            "/api-key/create",
            input,
            Some(settings),
        )
        .await
    }
    /// Session-bound management with optional metadata and quota visibility.
    pub async fn call(
        self,
        compile: impl Compiler,
        db: &impl Source,
        session: &str,
        path: &str,
        input: Value,
    ) -> Result<Value> {
        self.run(compile, db, session, path, input, None).await
    }
    async fn run(
        self,
        compile: impl Compiler,
        db: &impl Source,
        session: &str,
        path: &str,
        input: Value,
        settings: Option<Issuance>,
    ) -> Result<Value> {
        let tx = db
            .auth_connection()
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .await?;
        let store = Store(&tx, compile);
        let result = async {
            let mut out = dispatch(store, session, path, &input, false).await?;
            if let Some(s) = settings {
                let meta = s.metadata.map(|m| m.to_string());
                if meta
                    .as_ref()
                    .is_some_and(|m| !self.metadata || m.len() > 4096 || !m.starts_with('{'))
                {
                    return Err(err(400, "INVALID_METADATA"));
                }
                let (amount, interval) = match s.refill {
                    None => (None, None),
                    Some((a, i)) if self.refill && a > 0 && i > 0 => {
                        (Some(i64::from(a)), Some(i64::from(i)))
                    }
                    _ => return Err(err(400, "INVALID_REFILL")),
                };
                let remaining = s.remaining.map(i64::from).or(amount);
                let id = input_id(&out)?;
                if store
                    .execute(Op::Configure {
                        id,
                        metadata: meta.as_deref(),
                        amount,
                        interval,
                        remaining,
                    })
                    .await?
                    != 1
                {
                    return Err(err(500, "DATABASE_ERROR"));
                }
                out["remaining"] = json!(remaining);
            }
            if let Some(rows) = out.get_mut("apiKeys").and_then(Value::as_array_mut) {
                for row in rows {
                    self.project(store, row).await?;
                }
            } else if out.get("id").is_some() {
                self.project(store, &mut out).await?;
            }
            Ok(out)
        }
        .await;
        if result.is_ok() {
            tx.commit().await?
        } else {
            tx.rollback().await?
        }
        result
    }
}
fn input_id(v: &Value) -> Result<&str> {
    v["id"].as_str().ok_or(err(500, "DATABASE_ERROR"))
}
