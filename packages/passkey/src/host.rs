//! Host responsibilities. Only the facade has access to sessions and factors.
use auth_core::storage::passkeys::Op;
use axum::{
    http::{HeaderMap, StatusCode},
    response::Response,
};
use std::ops::Deref;
use webauthn_rs::prelude::Webauthn;

pub type AuthResult<T> = Result<T, (StatusCode, &'static str)>;

pub struct Principal {
    pub id: String,
    pub username: String,
    pub name: String,
    pub session: String,
}

/// Decoded in place while the host cursor still points at the record.
pub trait Row {
    fn text(&self, column: i32) -> AuthResult<Option<String>>;
    fn number(&self, column: i32) -> AuthResult<Option<i64>>;
}

/// Use a write transaction for metadata edits and a consistent read for listing.
/// Take consumes a live challenge exactly once. Add and Advance must enforce
/// the owner/session and counter predicates atomically in the host store.
pub trait Storage: Send + Sync + 'static {
    type Db: Send + Sync;
    type Tx: Deref<Target = Self::Db> + Send + Sync;
    fn connect(&self) -> AuthResult<Self::Db>;
    fn begin(
        &self,
        db: &Self::Db,
        write: bool,
    ) -> impl Future<Output = AuthResult<Self::Tx>> + Send;
    fn end(&self, tx: Self::Tx, commit: bool) -> impl Future<Output = AuthResult<()>> + Send;
    fn read<T: Send>(
        &self,
        db: &Self::Db,
        op: Op<'_>,
        decode: fn(&dyn Row) -> AuthResult<T>,
    ) -> impl Future<Output = AuthResult<Vec<T>>> + Send;
    fn write(&self, db: &Self::Db, op: Op<'_>) -> impl Future<Output = AuthResult<u64>> + Send;
}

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
