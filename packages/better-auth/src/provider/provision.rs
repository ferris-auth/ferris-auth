//! Explicit operator operation. Never called by startup or request routing.
use super::*;
use crate::storage::Source;
impl Service {
    /// Create a fresh, pre-approved binding. A duplicate or partial failure
    /// rolls the entire enrollment back. Never persist a raw signing secret.
    pub async fn provision(&self, db: &impl Source) -> io::Result<()> {
        let c = db.auth_connection();
        let tx = db::begin(&c).await.map_err(|_| fail())?;
        if self.insert(&tx).await.is_err() {
            let _ = tx.rollback().await;
            return Err(fail());
        }
        tx.commit().await.map_err(|_| fail())
    }
    async fn insert(&self, c: &Connection) -> Result<()> {
        let now = now_millis();
        let k = &self.key;
        let mut q = Query::insert();
        q.into_table("jwks")
            .columns(["id", "publicKey", "privateKey", "createdAt", "alg", "crv"])
            .values_panic([
                k.id.clone().into(),
                k.jwk.to_string().into(),
                format!("external:{}", k.id).into(),
                now.into(),
                "EdDSA".into(),
                "Ed25519".into(),
            ]);
        write(c, &q).await?;
        let Some(cl) = &self.client else {
            return Ok(());
        };
        let mut q = Query::insert();
        q.into_table("oauthClient")
            .columns([
                "id",
                "clientId",
                "disabled",
                "skipConsent",
                "scopes",
                "redirectUris",
                "tokenEndpointAuthMethod",
                "grantTypes",
                "responseTypes",
                "requirePKCE",
                "createdAt",
                "updatedAt",
            ])
            .values_panic([
                id().into(),
                cl.id.clone().into(),
                false.into(),
                false.into(),
                list(&cl.scope).into(),
                list(&cl.redirect).into(),
                "none".into(),
                list("authorization_code").into(),
                list("code").into(),
                true.into(),
                now.into(),
                now.into(),
            ]);
        write(c, &q).await?;
        let mut q = Query::insert();
        q.into_table("oauthResource")
            .columns([
                "id",
                "identifier",
                "name",
                "accessTokenTtl",
                "allowedScopes",
                "disabled",
                "createdAt",
                "updatedAt",
                "signingAlgorithm",
            ])
            .values_panic([
                id().into(),
                cl.resource.clone().into(),
                cl.resource.clone().into(),
                300i64.into(),
                list(&cl.scope).into(),
                false.into(),
                now.into(),
                now.into(),
                "EdDSA".into(),
            ]);
        write(c, &q).await?;
        let mut q = Query::insert();
        q.into_table("oauthClientResource")
            .columns(["id", "clientId", "resourceId", "createdAt"])
            .values_panic([
                id().into(),
                cl.id.clone().into(),
                cl.resource.clone().into(),
                now.into(),
            ]);
        write(c, &q).await
    }
}
pub fn list(value: &str) -> String {
    json!([value]).to_string()
}
