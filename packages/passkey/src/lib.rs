use webauthn_rs::prelude::*;
pub fn passkey() -> auth_core::Plugin {
    auth_core::Plugin::Passkey
}
pub fn relying_party(origin: &str) -> std::io::Result<Webauthn> {
    let bad = || std::io::Error::other("Invalid WebAuthn origin");
    let url = Url::parse(origin).map_err(|_| bad())?;
    if url.scheme() != "https" || url.origin().ascii_serialization() != origin {
        return Err(bad());
    }
    WebauthnBuilder::new(url.domain().ok_or_else(bad)?, &url)
        .and_then(|b| b.build())
        .map_err(|_| bad())
}

pub mod host;
mod routes;
pub use routes::routes;
pub mod options;
