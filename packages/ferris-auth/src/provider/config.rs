use super::*;
use std::{future::Future, pin::Pin};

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
pub type ToolResult<'a> = Pin<Box<dyn Future<Output = Option<Value>> + Send + 'a>>;
#[derive(Clone)]
pub struct Tool {
    pub name: &'static str,
    pub description: &'static str,
    pub run: for<'a> fn(&'a Connection, &'a Account) -> ToolResult<'a>,
}
#[derive(Clone)]
pub struct Service {
    pub(super) origin: String,
    pub(super) issuer: String,
    pub(super) key: Arc<Key>,
    pub(super) client: Option<Arc<Client>>,
    pub(super) handler: Option<ProtectedHandler>,
    pub(super) tool: Option<Tool>,
    pub(super) org_claim: Option<String>,
    pub(super) self_service: bool,
    pub(super) resources: Option<ResourcePolicy>,
    pub(super) clients: Option<ClientPolicy>,
    pub(super) private: Option<ConfidentialPolicy>,
    pub(super) oidc: bool,
    pub(super) dynamic: bool,
    pub(super) query_key: Option<Arc<ring::hmac::Key>>,
    pub(super) revoke_jwt: bool,
    pub(super) permit: fn(&Account) -> bool,
}
impl Service {
    pub fn new(origin: &str, kid: &str, seed: &[u8; 32]) -> io::Result<Self> {
        let base = secure(&format!("{origin}/")).ok_or_else(fail)?;
        if base.origin().ascii_serialization() != origin {
            return Err(fail());
        }
        Ok(Self {
            issuer: format!("{origin}/api/auth"),
            origin: origin.into(),
            key: Arc::new(Key::from_seed(kid, seed).ok_or_else(fail)?),
            client: None,
            handler: None,
            tool: None,
            org_claim: None,
            self_service: false,
            resources: None,
            clients: None,
            private: None,
            oidc: false,
            dynamic: false,
            query_key: None,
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
    pub fn with_tool(mut self, tool: Tool) -> io::Result<Self> {
        if self.handler.is_some()
            || self.tool.is_some()
            || tool.name.is_empty()
            || tool.name.len() > 128
            || !tool
                .name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        {
            return Err(fail());
        }
        self.tool = Some(tool);
        Ok(self)
    }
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
