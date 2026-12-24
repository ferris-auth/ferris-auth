//! Minimal context for protected host routes. No credential or token fields.
use super::{cookie, now_millis, users};
use crate::adapters::{Adapter, Operation};
use crate::storage::Source;
use libsql::Result;

pub struct Principal {
    pub user: Human,
    pub session: ActiveSession,
}
pub struct Human {
    pub id: String,
    pub role: String,
}
pub struct ActiveSession {
    pub id: String,
    pub user_id: String,
    pub active_organization_id: String,
    pub home: bool,
    pub expires_at: i64,
}

impl Adapter {
    /// Read the host-managed session with the same query and decoder used by
    /// get-session. Supply the single raw cookie, never a stored digest.
    pub async fn managed_session(self, db: &impl Source, token: &str) -> Result<Option<Principal>> {
        if token.len() != 43
            || !token
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Ok(None);
        }
        let digest = cookie::digest(token);
        let row = self
            .one(
                &db.auth_connection(),
                Operation::Lookup(true, &digest, now_millis()),
                users::read_session,
            )
            .await?;
        Ok(row.map(|r| {
            let s = r.session;
            Principal {
                user: Human {
                    id: r.user.id,
                    role: r.user.role,
                },
                session: ActiveSession {
                    id: s.id,
                    user_id: s.user_id,
                    active_organization_id: s.active_organization_id,
                    home: s.home,
                    expires_at: s.expires_at,
                },
            }
        }))
    }
}
