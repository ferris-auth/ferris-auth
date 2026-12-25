use super::*;
pub async fn token(State(s): State<Arc<Server>>, h: HeaderMap) -> Result<Json<Value>> {
    origin(&h, &s.browser)?;
    let c = s.connection()?;
    oauth::run(&c, async |tx| {
        s.live_key(tx).await?;
        let a = s.browser_account(tx, &h).await?;
        let t = now_millis() / 1000;
        let v = json!({"iss":s.issuer,"aud":s.origin,"sid":a.session,"sub":a.user,
            "iat":t,"exp":t+300,"jti":uuid::Uuid::now_v7().to_string(),
            "binding":oauth::session_binding(&a,"session")});
        let raw = s.key.issue("JWT", &v).ok_or(Denied)?;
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
        oauth::run(&c, async |tx| {
            self.live_key(tx).await?;
            let a = self
                .session_account(tx, v["sid"].as_str().ok_or(Denied)?)
                .await?;
            ensure(v["sub"] == a.user && v["binding"] == oauth::session_binding(&a, "session"))?;
            Ok(v)
        })
        .await
        .ok()
    }
}
