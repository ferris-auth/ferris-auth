use super::*;

pub(super) async fn link(tx: &Connection, key: &str, aud: &str) -> Result<String> {
    let mut q = Query::select();
    q.column("id")
        .from("oauthClientResource")
        .and_where(Expr::col("clientId").eq(key))
        .and_where(Expr::col("resourceId").eq(aud));
    Ok(one(tx, &q).await?.get(0)?)
}

impl MachineGrant {
    pub(super) async fn current(
        &self,
        s: &Server,
        tx: &Connection,
        scope: &[String],
    ) -> Result<String> {
        s.live_key(tx).await?;
        let mut q = Query::select();
        q.columns(["id", "clientCredentialsScopes"])
            .from("oauthClient")
            .and_where(Expr::col("clientId").eq(self.client.as_str()))
            .and_where(Expr::col("referenceId").eq(self.organization.as_str()))
            .and_where(Expr::col("userId").is_null())
            .and_where(Expr::col("clientSecret").is_not_null())
            .and_where(Expr::col("disabled").eq(false))
            .and_where(Expr::col("tokenEndpointAuthMethod").eq("client_secret_post"))
            .and_where(Expr::col("grantTypes").eq(provision::list("client_credentials")))
            .and_where(
                Expr::col("dpopBoundAccessTokens")
                    .is_null()
                    .or(Expr::col("dpopBoundAccessTokens").eq(false)),
            );
        let row = one(tx, &q).await?;
        let client = row.get::<String>(0)?;
        let allowed: Vec<String> =
            serde_json::from_str(&row.get::<String>(1)?).map_err(|_| Denied)?;
        drop(row);
        let mut q = Query::select();
        q.columns(["id", "policyVersion", "allowedScopes"])
            .from("oauthResource")
            .and_where(Expr::col("identifier").eq(self.resource.as_str()))
            .and_where(Expr::col("disabled").eq(false))
            .and_where(Expr::col("accessTokenTtl").eq(300i64))
            .and_where(Expr::col("signingAlgorithm").eq("EdDSA"))
            .and_where(Expr::col("customClaims").is_null())
            .and_where(Expr::col("signingKeyId").is_null())
            .and_where(
                Expr::col("dpopBoundAccessTokensRequired")
                    .is_null()
                    .or(Expr::col("dpopBoundAccessTokensRequired").eq(false)),
            );
        let row = one(tx, &q).await?;
        let resource = row.get::<String>(0)?;
        let version = row.get::<Option<i64>>(1)?;
        let scopes: Vec<String> =
            serde_json::from_str(&row.get::<String>(2)?).map_err(|_| Denied)?;
        drop(row);
        ensure(
            !scope.is_empty()
                && scope
                    .iter()
                    .all(|v| self.scopes.contains(v) && allowed.contains(v) && scopes.contains(v)),
        )?;
        let link = link(tx, &self.client, &self.resource).await?;
        Ok(digest(
            &json!([
                client,
                resource,
                self.organization,
                link,
                version,
                allowed,
                scopes
            ])
            .to_string(),
        ))
    }
}
