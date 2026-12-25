use super::*;

#[derive(Clone)]
pub struct Service {
    pub(super) inner: oauth::Service,
    pub(super) key: Arc<Key>,
    pub(super) origin: String,
    pub(super) issuer: String,
    pub(super) tool: Option<Tool>,
    pub(super) handler: Option<ProtectedHandler>,
}
impl std::ops::Deref for Service {
    type Target = oauth::Service;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}
impl Service {
    pub fn new(origin: &str, kid: &str, seed: &[u8; 32]) -> io::Result<Self> {
        let key = Arc::new(Key::from_seed(kid, seed).ok_or_else(fail)?);
        Ok(Self {
            inner: oauth::Service::new(origin, key.clone())?,
            key,
            origin: origin.into(),
            issuer: format!("{origin}/api/auth"),
            tool: None,
            handler: None,
        })
    }
    pub fn client(
        mut self,
        id: &str,
        redirect: &str,
        resource: &str,
        scope: &str,
        permit: fn(&Account) -> bool,
    ) -> io::Result<Self> {
        self.inner = self.inner.client(id, redirect, resource, scope, permit)?;
        Ok(self)
    }
    pub fn openid_client(
        mut self,
        id: &str,
        redirect: &str,
        permit: fn(&Account) -> bool,
    ) -> io::Result<Self> {
        self.inner = self.inner.openid_client(id, redirect, permit)?;
        Ok(self)
    }
    pub fn signed_queries(mut self, secret: &[u8]) -> io::Result<Self> {
        self.inner = self.inner.signed_queries(secret)?;
        Ok(self)
    }
    /// Choose a same-origin consent continuation page. Requires signed queries.
    pub fn continuation_consent_page(mut self, page: &str) -> io::Result<Self> {
        self.inner = self.inner.continuation_consent_page(page)?;
        Ok(self)
    }

    /// Opt in to same-origin authorization GET redirects and continuation.
    pub fn authorization_redirects(mut self, login: &str, consent: &str) -> io::Result<Self> {
        self.inner = self.inner.authorization_redirects(login, consent)?;
        Ok(self)
    }

    pub fn organization_claim(mut self, name: &str) -> io::Result<Self> {
        self.inner = self.inner.organization_claim(name)?;
        Ok(self)
    }
    pub fn machine_grant(mut self, g: MachineGrant) -> io::Result<Self> {
        self.inner = self.inner.machine_grant(g)?;
        Ok(self)
    }
    pub fn client_privileges(mut self, p: ClientPolicy) -> Self {
        self.inner = self.inner.client_privileges(p);
        self
    }
    pub fn resource_privileges(mut self, p: ResourcePolicy) -> Self {
        self.inner = self.inner.resource_privileges(p);
        self
    }
    pub fn confidential_clients(mut self, p: ConfidentialPolicy) -> Self {
        self.inner = self.inner.confidential_clients(p);
        self
    }
    /// Opt in to policy-checked default resource links on admin client creation.
    pub fn admin_client_default_resource(mut self) -> Self {
        self.inner = self.inner.admin_client_default_resource();
        self
    }
    pub fn dynamic_registration(mut self) -> Self {
        self.inner = self.inner.dynamic_registration();
        self
    }
    pub fn targeted_revocation(mut self) -> Self {
        self.inner = self.inner.targeted_revocation();
        self
    }
    pub fn self_service(mut self) -> Self {
        self.inner = self.inner.self_service();
        self
    }
}
