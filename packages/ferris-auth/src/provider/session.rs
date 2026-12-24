use super::*;
pub async fn token(State(s): State<Arc<Server>>, h: HeaderMap) -> Result<Json<Value>> {
    origin(&h, &s.browser)?;
    let c = s.connection()?;
    db::run(&c, async |tx| {
        s.live_key(tx).await?;
        let a = s.browser_account(tx, &h).await?;
        let raw = s.sign(
            &a,
            &id(),
            &tickets::binding(&a, "session"),
            false,
            now_millis() / 1000,
        )?;
        Ok(Json(json!({"token":raw})))
    })
    .await
}

impl Service {
    /// Host-only check for the current session. Never accepts OAuth tokens.
    pub async fn verify_session_token(
        &self,
        source: &impl crate::storage::Source,
        raw: &str,
    ) -> Option<Value> {
        let v = self.key.verify(raw, "JWT", &self.issuer, &self.origin)?;
        let c = source.auth_connection();
        db::run(&c, async |tx| {
            self.live_key(tx).await?;
            let a = self.account(tx, "id", claims::text(&v, "sid")?).await?;
            ensure(v["sub"] == a.user && v["binding"] == tickets::binding(&a, "session"))?;
            Ok(v)
        })
        .await
        .ok()
    }
}
