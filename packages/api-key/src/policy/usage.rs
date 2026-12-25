use super::*;
impl KeyPolicy {
    pub(crate) async fn project(self, db: Store<'_, impl Compiler>, out: &mut Value) -> Result<()> {
        if !self.metadata && !self.refill {
            return Ok(());
        }
        let row = db
            .query(Op::Inspect(input_id(out)?))
            .await?
            .next()
            .await?
            .ok_or(err(404, "KEY_NOT_FOUND"))?;
        if self.metadata {
            if let Some(s) = row.get::<Option<String>>(0)? {
                let v: Value =
                    serde_json::from_str(&s).map_err(|_| err(500, "INVALID_METADATA"))?;
                if !v.is_object() || s.len() > 4096 {
                    return Err(err(500, "INVALID_METADATA"));
                }
                out["metadata"] = v;
            }
        }
        if self.refill {
            out["refillAmount"] = json!(row.get::<Option<i64>>(1)?);
            out["refillInterval"] = json!(row.get::<Option<i64>>(2)?);
            out["lastRefillAt"] =
                json!(row.get::<Option<i64>>(3)?.map(output::date).transpose()?);
        }
        Ok(())
    }
    /// Verify one server-selected permission and debit both limits atomically.
    pub async fn verify(
        self,
        compile: impl Compiler,
        db: &impl Source,
        raw: &str,
        config: &str,
        org: &str,
        resource: &str,
        action: &str,
    ) -> Result<Value> {
        self.verify_with_retry(compile, db, raw, config, org, resource, action, &mut None)
            .await
    }

    pub(super) async fn verify_with_retry(
        self,
        compile: impl Compiler,
        db: &impl Source,
        raw: &str,
        config: &str,
        org: &str,
        resource: &str,
        action: &str,
        retry_ms: &mut Option<i64>,
    ) -> Result<Value> {
        let tx = db
            .auth_connection()
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .await?;
        let result = verify::consume(
            Store(&tx, compile),
            raw,
            config,
            org,
            resource,
            action,
            self,
            retry_ms,
        )
        .await;
        // KEY_EXPIRED is returned only after the scoped delete succeeds.
        if result.is_ok() || result.as_ref().is_err_and(|e| e.code == "KEY_EXPIRED") {
            tx.commit().await?
        } else {
            tx.rollback().await?
        }
        result
    }

    /// Transient identity for this one authorized action. Never create a stored
    /// session, return a bearer credential, or treat this as browser login.
    pub async fn session(
        self,
        compile: impl Compiler,
        db: &impl Source,
        raw: &str,
        org: &str,
        resource: &str,
        action: &str,
    ) -> Result<Value> {
        if !self.user_sessions {
            return Err(err(401, "UNAUTHORIZED"));
        }
        let r = self
            .verify(compile, db, raw, "user", org, resource, action)
            .await?;
        let k = &r["key"];
        Ok(
            json!({"id":k["id"],"userId":k["referenceId"],"expiresAt":k["expiresAt"],
            "organizationId":org,"permissions":k["permissions"]}),
        )
    }
}
