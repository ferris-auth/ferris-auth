//! Exact pre-registered, public authorization-code clients.
use oauth2::{PkceCodeChallenge, PkceCodeVerifier};
use serde::{Deserialize, Serialize};
pub use url::Url;

pub fn oauth_provider() -> auth_core::Plugin {
    auth_core::Plugin::OAuthProvider { mcp: false }
}

pub fn secure(input: &str) -> Option<Url> {
    let u = Url::parse(input).ok()?;
    (u.scheme() == "https"
        && u.host().is_some()
        && u.username().is_empty()
        && u.password().is_none()
        && u.query().is_none()
        && u.fragment().is_none()
        && u.as_str() == input)
        .then_some(u)
}
#[derive(Clone)]
pub struct Client {
    pub id: String,
    pub redirect: String,
    pub resource: String,
    pub scope: String,
}
impl Client {
    pub fn new(id: &str, redirect: &str, resource: &str, scope: &str) -> Option<Self> {
        secure(redirect)?;
        secure(resource)?;
        if !atom(id) || !atom(scope) {
            return None;
        }
        Some(Self {
            id: id.into(),
            redirect: redirect.into(),
            resource: resource.into(),
            scope: scope.into(),
        })
    }
}
fn atom(v: &str) -> bool {
    !v.is_empty()
        && v.len() <= 128
        && v.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.:".contains(&b))
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub client_id: String,
    pub redirect_uri: String,
    pub response_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nonce: Option<String>,
    pub scope: String,
    pub resource: String,
    pub state: String,
    pub code_challenge: String,
    pub code_challenge_method: String,
}
impl Request {
    pub fn matches(&self, c: &Client) -> bool {
        self.client_id == c.id
            && self.redirect_uri == c.redirect
            && self.resource == c.resource
            && self.response_type == "code"
            && matches!(self.prompt.as_deref(), None | Some("consent"))
            && self.nonce.as_ref().is_none_or(|v| {
                c.scope == "openid"
                    && !v.is_empty()
                    && v.len() <= 512
                    && !v.chars().any(char::is_control)
            })
            && self.scope == c.scope
            && !self.state.is_empty()
            && self.state.len() <= 512
            && !self.state.chars().any(char::is_control)
            && self.code_challenge_method == "S256"
            && self.code_challenge.len() == 43
            && self
                .code_challenge
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
    }
    pub fn exchange(&self, t: &Token) -> bool {
        let v = &t.code_verifier;
        self.client_id == t.client_id
            && self.redirect_uri == t.redirect_uri
            && self.resource == t.resource
            && t.grant_type == "authorization_code"
            && (43..=128).contains(&v.len())
            && v.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.~".contains(&b))
            && PkceCodeChallenge::from_code_verifier_sha256(&PkceCodeVerifier::new(v.clone()))
                .as_str()
                == self.code_challenge
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Token {
    pub client_id: String,
    pub redirect_uri: String,
    pub resource: String,
    pub grant_type: String,
    pub code: String,
    pub code_verifier: String,
}

#[cfg(feature = "server")]
pub mod provider;
#[cfg(feature = "server")]
mod storage;
