//! Bind the plugin to the same session issuer, captcha and factor policy as password login.
use super::*;
use crate::adapters::Operation;
use crate::auth::{
    read_user,
    session::{create_session, lookup_on},
};
use auth_passkey::host::{Host, Principal};
use axum::response::Response;

mod browser;
mod storage;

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
        let (tx, principal) = self.begin_verified(h, password).await?;
        tx.rollback().await.map_err(unavailable)?;
        Ok(principal)
    }
    async fn begin_verified(
        &self, h: &HeaderMap, password: String,
    ) -> AuthResult<(Self::Tx, Principal)> {
        let (tx, session) = factors::access::setup(self, h, password).await?;
        Ok((tx, session.into()))
    }
    async fn admit_login(
        &self,
        username: &str,
        captcha: Option<String>,
    ) -> AuthResult<(Self::Attempt, String)> {
        let permit = super::super::sign_in::admit(self)?;
        self.identity.challenge(captcha).await?;
        let normalize = self.managed.and_then(|policy| policy.normalize_username)
            .unwrap_or(super::super::credentials::normalize_username);
        let name = normalize(username).ok_or_else(denied)?;
        Ok((permit, name))
    }
    async fn factor(
        &self,
        db: &Self::Db,
        user: &str,
        code: Option<String>,
    ) -> AuthResult<Self::Verified> {
        let record = self
            .adapter
            .one(
                db,
                Operation::ById(self.managed.is_some(), user, now_millis()),
                read_user,
            )
            .await
            .map_err(unavailable)?
            .ok_or_else(denied)?;
        super::factor(self, db, &record, code).await?;
        Ok(record)
    }
    async fn issue(
        &self,
        db: &Self::Db,
        h: &HeaderMap,
        record: Self::Verified,
    ) -> AuthResult<Response> {
        create_session(db, h, record, self, Default::default()).await
    }

    async fn enrollment(&self, db: &Self::Db, h: &HeaderMap) -> AuthResult<Principal> {
        let mut session = lookup_on(db, h, self).await?.ok_or_else(denied)?;
        let created = chrono::DateTime::parse_from_rfc3339(&session.session.created_at)
            .map_err(unavailable)?
            .timestamp_millis();
        if self.managed.is_some_and(|policy| policy.legacy_passkey_routes)
            || session.session.impersonated_by.is_some()
            || !(0..86_400_000).contains(&(now_millis() - created))
        {
            return Err((Code::FORBIDDEN, "Session is not fresh"));
        }
        session.user.name = session.user.email.clone();
        session.user.username = session.user.email.clone();
        Ok(session.into())
    }

    async fn admit_discovery(&self, h: &HeaderMap) -> AuthResult<Self::Attempt> {
        let permit = super::super::sign_in::admit(self)?;
        let captcha = h
            .get("cf-turnstile-response")
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned);
        self.identity.challenge(captcha).await?;
        Ok(permit)
    }

    async fn issue_on(
        &self,
        db: &Self::Db,
        h: &HeaderMap,
        record: Self::Verified,
        registration: Option<Value>,
    ) -> AuthResult<Response> {
        let issued =
            crate::auth::issue::create_session_on(db, h, record, self, Default::default()).await?;
        browser::response(self, db, issued, registration).await
    }
}
