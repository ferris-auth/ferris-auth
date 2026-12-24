use super::*;
use provision::list;
impl Service {
    pub(super) async fn live_key(&self, db: &Connection) -> Result<()> {
        let mut q = Query::select();
        q.column("id")
            .from("jwks")
            .and_where(Expr::col("id").eq(self.key.id.as_str()))
            .and_where(Expr::col("publicKey").eq(self.key.jwk.to_string()))
            .and_where(Expr::col("privateKey").eq(format!("external:{}", self.key.id)))
            .and_where(Expr::col("alg").eq("EdDSA"))
            .and_where(Expr::col("crv").eq("Ed25519"))
            .and_where(
                Expr::col("expiresAt")
                    .is_null()
                    .or(Expr::col("expiresAt").gt(now_millis())),
            );
        one(db, &q).await?;
        Ok(())
    }
}
impl Server {
    pub async fn binding(&self, db: &Connection) -> Result<String> {
        self.live_key(db).await?;
        let c = self.client()?;
        let mut q = Query::select();
        q.column("id")
            .from("oauthClient")
            .and_where(Expr::col("clientId").eq(c.id.as_str()))
            .and_where(Expr::col("clientSecret").is_null())
            .and_where(Expr::col("disabled").eq(false))
            .and_where(Expr::col("skipConsent").eq(false))
            .and_where(Expr::col("requirePKCE").eq(true))
            .and_where(Expr::col("tokenEndpointAuthMethod").eq("none"))
            .and_where(Expr::col("redirectUris").eq(list(&c.redirect)))
            .and_where(Expr::col("scopes").eq(list(&c.scope)))
            .and_where(Expr::col("grantTypes").eq(list("authorization_code")))
            .and_where(Expr::col("responseTypes").eq(list("code")));
        let a = one(db, &q).await?.get::<String>(0)?;
        let mut q = Query::select();
        q.columns(["id", "policyVersion"])
            .from("oauthResource")
            .and_where(Expr::col("identifier").eq(c.resource.as_str()))
            .and_where(Expr::col("disabled").eq(false))
            .and_where(Expr::col("signingAlgorithm").eq("EdDSA"))
            .and_where(Expr::col("allowedScopes").eq(list(&c.scope)))
            .and_where(Expr::col("accessTokenTtl").eq(300i64));
        let row = one(db, &q).await?;
        let b = row.get::<String>(0)?;
        let revision = row.get::<Option<i64>>(1)?;
        drop(row);
        let mut q = Query::select();
        q.column("id")
            .from("oauthClientResource")
            .and_where(Expr::col("resourceId").eq(c.resource.as_str()))
            .and_where(Expr::col("clientId").eq(c.id.as_str()));
        let link = one(db, &q).await?.get::<String>(0)?;
        // Keep existing bindings byte-identical until resource policy changes.
        let mut binding = json!([self.issuer, self.key.id, a, b, link]);
        if let Some(version) = revision {
            binding.as_array_mut().ok_or(Denied)?.push(json!(version));
        }
        Ok(digest(&binding.to_string()))
    }
}
