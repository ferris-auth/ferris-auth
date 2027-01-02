//! Host responsibilities. Only the facade has access to sessions and factors.
use axum::{
    http::{HeaderMap, StatusCode},
    response::Response,
};
use webauthn_rs::prelude::Webauthn;

pub type AuthResult<T> = Result<T, (StatusCode, &'static str)>;

pub struct Principal {
    pub id: String,
    pub username: String,
    pub name: String,
    pub session: String,
}

mod storage;
pub use storage::{Row, Storage};

pub trait Host: Storage {
    type Attempt: Send;
    type Verified: Send;
    fn web(&self) -> AuthResult<&Webauthn>;
    fn current(
        &self,
        db: &Self::Db,
        headers: &HeaderMap,
    ) -> impl Future<Output = AuthResult<Principal>> + Send;
    fn recheck(
        &self,
        headers: &HeaderMap,
        password: String,
    ) -> impl Future<Output = AuthResult<Principal>> + Send;
    /// Verify outside the transaction, then bind the write to the same principal.
    /// Hosts with credential storage should also check for password rotation here.
    fn begin_verified(
        &self,
        headers: &HeaderMap,
        password: String,
    ) -> impl Future<Output = AuthResult<(Self::Tx, Principal)>> + Send {
        async move {
            let proof = self.recheck(headers, password).await?;
            let db = self.connect()?;
            let tx = self.begin(&db, true).await?;
            match self.current(&tx, headers).await {
                Ok(now) if now.id == proof.id && now.session == proof.session => Ok((tx, now)),
                result => {
                    self.end(tx, false).await?;
                    Err(result.err().unwrap_or((StatusCode::UNAUTHORIZED, "Authentication required")))
                }
            }
        }
    }
    /// Hold the rate limit permit until challenge creation finishes.
    fn admit_login(
        &self,
        username: &str,
        captcha: Option<String>,
    ) -> impl Future<Output = AuthResult<(Self::Attempt, String)>> + Send;
    /// Recheck eligibility and any required additional factor before advancing the key.
    fn factor(
        &self,
        db: &Self::Db,
        user: &str,
        code: Option<String>,
    ) -> impl Future<Output = AuthResult<Self::Verified>> + Send;
    fn issue(
        &self,
        db: &Self::Db,
        headers: &HeaderMap,
        verified: Self::Verified,
    ) -> impl Future<Output = AuthResult<Response>> + Send;

    fn options(&self) -> crate::options::Options {
        Default::default()
    }
    /// Standalone enrollment must use an authoritative, fresh session.
    /// Hosts that only support password confirmation keep this disabled.
    fn enrollment(
        &self,
        _db: &Self::Db,
        _h: &HeaderMap,
    ) -> impl Future<Output = AuthResult<Principal>> + Send {
        async { Err((StatusCode::UNAUTHORIZED, "Authentication required")) }
    }
    /// Apply the same throttling and captcha policy as named login.
    fn admit_discovery(
        &self,
        _h: &HeaderMap,
    ) -> impl Future<Output = AuthResult<Self::Attempt>> + Send {
        async { Err((StatusCode::UNAUTHORIZED, "Authentication required")) }
    }
    /// Issue on the caller's transaction. Merge any public registration fields
    /// with the public session and user. Return the cookie only after commit.
    fn issue_on(
        &self,
        _tx: &Self::Db,
        _h: &HeaderMap,
        _verified: Self::Verified,
        _registration: Option<serde_json::Value>,
    ) -> impl Future<Output = AuthResult<Response>> + Send {
        async {
            Err((
                StatusCode::SERVICE_UNAVAILABLE,
                "Session issuance unavailable",
            ))
        }
    }
}
