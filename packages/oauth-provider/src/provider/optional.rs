use super::*;
pub(super) fn optional(s: &Service, mut r: Router<Arc<Server>>) -> Router<Arc<Server>> {
    if s.query_key.is_some() {
        r = self_service::continuation(r);
    }
    if s.clients.is_some() {
        r = clients::routes(r);
    }
    if s.self_service {
        r = self_service::routes(r);
    }
    if s.private.is_some() {
        r = confidential::routes(r);
    }
    if s.oidc {
        r = oidc::routes(r);
    }
    r
}

impl Service {
    /// Opt in to form authorization and signed-in client and consent endpoints.
    /// Limits consent changes to the active organization and reductions of scope.
    pub fn self_service(mut self) -> Self {
        self.self_service = true;
        self
    }
    /// Application extension for immediate, targeted JWT disconnection.
    pub fn targeted_revocation(mut self) -> Self {
        self.revoke_jwt = true;
        self
    }
    /// Optional application claim. Never derive tenancy from inbound claims.
    pub fn organization_claim(mut self, name: &str) -> io::Result<Self> {
        if !name.ends_with("_id")
            || name == "client_id"
            || name.len() > 64
            || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        {
            return Err(fail());
        }
        self.org_claim = Some(name.into());
        Ok(self)
    }
}
