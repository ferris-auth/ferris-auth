//! Bind the plugin to the same session issuer, captcha and factor policy as password login.
use super::*;
use crate::adapters::Operation;
use crate::auth::{
    read_user,
    session::{create_session, lookup_on},
};
use auth_passkey::host::{Host, Principal};
use axum::response::Response;

mod storage;

impl From<SessionResponse> for Principal {
    fn from(s: SessionResponse) -> Self {
        Self {
            id: s.user.id,
            session: s.session.id,
            username: s.user.username,
            name: s.user.name,
        }
    }
}

impl Host for Auth {
    type Attempt = tokio::sync::OwnedMutexGuard<(std::time::Instant, u8)>;
    type Verified = User;

    fn web(&self) -> AuthResult<&Webauthn> {
        Ok(&self.identity.advanced()?.web)
    }
    async fn current(&self, db: &Self::Db, h: &HeaderMap) -> AuthResult<Principal> {
        Ok(lookup_on(db, h, self).await?.ok_or_else(denied)?.into())
    }
    async fn recheck(&self, h: &HeaderMap, password: String) -> AuthResult<Principal> {
        Ok(super::recheck(self, h, password).await?.into())
    }
    async fn admit_login(
        &self,
        username: &str,
        captcha: Option<String>,
    ) -> AuthResult<(Self::Attempt, String)> {
        let permit = super::super::sign_in::admit(self)?;
        self.identity.challenge(captcha).await?;
        let name = super::super::credentials::normalize_username(username).ok_or_else(denied)?;
        Ok((permit, name))
    }
    async fn factor(&self, db: &Self::Db, user: &str, code: Option<String>) -> AuthResult<Self::Verified> {
        let record = self
            .adapter
            .one(db, Operation::ById(self.managed, user, now_millis()), read_user)
            .await
            .map_err(unavailable)?
            .ok_or_else(denied)?;
        super::factor(self, db, &record, code).await?;
        Ok(record)
    }
    async fn issue(&self, db: &Self::Db, h: &HeaderMap, record: Self::Verified) -> AuthResult<Response> {
        create_session(db, h, record, self, Default::default()).await
    }
}
