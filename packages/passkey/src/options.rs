//! Optional hooks run on the server. They cannot switch the registration owner,
//! change signature checks, or lower the library's user verification policy.
use crate::host::{AuthResult, Principal};
use axum::http::HeaderMap;
use serde_json::{Map, Value};
use webauthn_rs::prelude::*;

pub type Extensions = fn(&HeaderMap) -> AuthResult<Map<String, Value>>;

pub struct Registered<'a> {
    pub owner: &'a Principal,
    pub credential: &'a Passkey,
    pub response: &'a RegisterPublicKeyCredential,
    pub context: Option<&'a str>,
}

pub struct Authenticated<'a> {
    pub user_id: &'a str,
    pub result: &'a AuthenticationResult,
    pub response: &'a PublicKeyCredential,
}

#[derive(Default)]
pub struct Options {
    pub rp_name: Option<String>,
    pub attachment: Option<AuthenticatorAttachment>,
    pub require_resident_key: bool,
    /// Restrict the algorithms offered by webauthn-rs. Empty uses its secure defaults.
    pub algorithms: Vec<COSEAlgorithm>,
    pub registration_extensions: Option<Extensions>,
    pub authentication_extensions: Option<Extensions>,
    /// Return an optional fallback name. A name in the client's request takes priority.
    pub after_registration: Option<fn(Registered<'_>) -> AuthResult<Option<String>>>,
    pub after_authentication: Option<fn(Authenticated<'_>) -> AuthResult<()>>,
}
