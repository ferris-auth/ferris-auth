use super::*;
use axum::{
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use ferris_auth_passkey::host::{Host, Principal};
use std::sync::Mutex;
use webauthn_rs::prelude::Webauthn;

pub struct Fixture {
    pub web: Webauthn,
    pub data: Mutex<storage::Data>,
}
pub const USER: &str = "0193f81e-8f5d-7752-9331-aa05473c2ccd";
const DENIED: (StatusCode, &str) = (StatusCode::UNAUTHORIZED, "Denied");

pub fn app(managed: bool) -> Router {
    ferris_auth_passkey::routes::<Fixture>(managed).with_state(std::sync::Arc::new(Fixture {
        web: ferris_auth_passkey::relying_party(ORIGIN).unwrap(),
        data: Mutex::default(),
    }))
}

impl Host for Fixture {
    type Attempt = ();
    type Verified = ();
    fn web(&self) -> AuthResult<&Webauthn> {
        Ok(&self.web)
    }
    async fn current(&self, _: &(), h: &HeaderMap) -> AuthResult<Principal> {
        let session = h.get("session").ok_or(DENIED)?.to_str().unwrap();
        Ok(Principal {
            id: USER.into(),
            username: "fixture".into(),
            name: "Fixture".into(),
            session: session.into(),
        })
    }
    async fn recheck(&self, h: &HeaderMap, password: String) -> AuthResult<Principal> {
        if password != "fixture" {
            return Err(DENIED);
        }
        self.current(&(), h).await
    }
    async fn admit_login(&self, name: &str, _: Option<String>) -> AuthResult<((), String)> {
        Ok(((), name.into()))
    }
    async fn factor(&self, _: &(), user: &str, code: Option<String>) -> AuthResult<()> {
        assert_eq!(user, USER);
        if code.as_deref() != Some("fixture") {
            return Err(DENIED);
        }
        Ok(())
    }
    async fn issue(&self, _: &(), _: &HeaderMap, _: ()) -> AuthResult<Response> {
        assert!(self.data.lock().unwrap().advanced);
        Ok(StatusCode::OK.into_response())
    }
}
