use super::*;
pub(super) mod grants;
pub use grants::MachineGrant;
mod assertion;
mod inspect;
mod keys;
mod rotate;

pub enum ConfidentialAction<'a> {
    Introspect,
    RotateKeys,
    RotateSecret(&'a Account),
}
/// Explicitly allow an action for this confidential client and its
/// owner organization. The host provisions these clients separately.
pub type ConfidentialPolicy = fn(ConfidentialAction<'_>, &str, &str) -> bool;
impl Service {
    /// Enable linked, organization-owned introspectors with client_secret_post.
    /// This does not grant access to the token endpoint.
    pub fn confidential_clients(mut self, policy: ConfidentialPolicy) -> Self {
        self.private = Some(policy);
        self
    }
}

pub(super) fn routes(r: Router<Arc<Server>>) -> Router<Arc<Server>> {
    r.route("/api/auth/oauth2/introspect", post(inspect::endpoint))
        .route("/api/auth/oauth2/client/rotate-keys", post(keys::endpoint))
        .route(
            "/api/auth/oauth2/client/rotate-secret",
            post(rotate::secret),
        )
}

async fn owner(s: &Service, c: &Connection, key: &str, secret: Option<&str>) -> Result<String> {
    ensure(s.client.as_ref().ok_or(Denied)?.id != key)?;
    let mut q = Query::select();
    q.column("referenceId")
        .from("oauthClient")
        .and_where(Expr::col("clientId").eq(key))
        .and_where(Expr::col("disabled").eq(false))
        .and_where(Expr::col("userId").is_null())
        .and_where(Expr::col("tokenEndpointAuthMethod").eq("client_secret_post"))
        .and_where(Expr::col("clientSecret").is_not_null());
    if let Some(password) = secret {
        ensure(!password.is_empty())?;
        q.and_where(Expr::col("clientSecret").eq(digest(password)));
    }
    let org = one(c, &q).await?.get::<String>(0)?;
    ensure(!org.is_empty())?;
    Ok(org)
}
