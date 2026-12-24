use super::*;

/// All values are server-resolved at the time of the request.
pub struct Account {
    pub user: String,
    pub organization: String,
    pub membership: String,
    pub session: String,
    pub role: String,
    pub platform_role: String,
    pub home: bool,
}
#[derive(Clone)]
pub struct Service {
    pub(super) origin: String,
    pub(super) issuer: String,
    pub(super) key: Arc<Key>,
    pub(super) client: Option<Arc<Client>>,
    pub(super) org_claim: Option<String>,
    pub(super) self_service: bool,
    pub(super) resources: Option<ResourcePolicy>,
    pub(super) clients: Option<ClientPolicy>,
    pub(super) admin_default_resource: bool,
    pub(super) grants: Vec<MachineGrant>,
    pub(super) private: Option<ConfidentialPolicy>,
    pub(super) oidc: bool,
    pub(super) dynamic: bool,
    pub(super) query_key: Option<Arc<ring::hmac::Key>>,
    pub(super) authorization_login_page: Option<String>,
    pub(super) continuation_page: Option<String>,
    pub(super) revoke_jwt: bool,
    pub(super) permit: fn(&Account) -> bool,
}
impl Service {
    pub fn new(origin: &str, host: Arc<dyn Host>) -> io::Result<Self> {
        let base = secure(&format!("{origin}/")).ok_or_else(fail)?;
        if base.origin().ascii_serialization() != origin {
            return Err(fail());
        }
        Ok(Self {
            issuer: format!("{origin}/api/auth"),
            origin: origin.into(),
            key: Arc::new(Key::new(host)?),
            client: None,
            org_claim: None,
            self_service: false,
            resources: None,
            clients: None,
            admin_default_resource: false,
            grants: Vec::new(),
            private: None,
            oidc: false,
            dynamic: false,
            query_key: None,
            authorization_login_page: None,
            continuation_page: None,
            revoke_jwt: false,
            permit: |_| false,
        })
    }
    /// One pre-approved public client. No request can register a new client.
    pub fn client(
        mut self,
        id: &str,
        redirect: &str,
        resource: &str,
        scope: &str,
        permit: fn(&Account) -> bool,
    ) -> io::Result<Self> {
        let client = Client::new(id, redirect, resource, scope).ok_or_else(fail)?;
        if self.client.is_some() {
            return Err(fail());
        }
        self.client = Some(Arc::new(client));
        self.permit = permit;
        Ok(self)
    }
}
