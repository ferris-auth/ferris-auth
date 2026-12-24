use super::*;
use crate::adapters::Operation;
use auth_core::storage::system::Op;
use axum::http::HeaderMap;

pub(super) struct Current {
    pub id: String,
    pub user: String,
    pub organization: Option<String>,
    pub expires: i64,
}

impl Current {
    pub async fn change(
        &self,
        auth: &Auth,
        db: &Connection,
        headers: &HeaderMap,
        target: Option<&str>,
    ) -> AuthResult<()> {
        let op = Op::ChangeSelection {
            session: &self.id,
            user: &self.user,
            target,
            at: now_millis(),
        };
        if auth
            .adapter
            .execute(db, Operation::System(op))
            .await
            .map_err(unavailable)?
            != 1
        {
            return Err(identity::denied());
        }
        let updated = Self::read(auth, db, headers)
            .await?
            .filter(|s| s.id == self.id && s.user == self.user)
            .ok_or_else(identity::denied)?;
        if updated.organization.as_deref() != target {
            return Err(identity::denied());
        }
        Ok(())
    }

    pub async fn read(
        auth: &Auth,
        db: &Connection,
        headers: &HeaderMap,
    ) -> AuthResult<Option<Self>> {
        if let Some(found) = session::lookup_on(db, headers, auth).await? {
            let s = found.session;
            return Ok(Some(Self {
                id: s.id,
                user: s.user_id,
                organization: Some(s.active_organization_id),
                expires: s.expires_at,
            }));
        }
        let value = users::unselected::read(auth.adapter, db, &auth.plugins, headers)
            .await
            .map_err(unavailable)?;
        value
            .map(|v| {
                let read = |name: &str| v["session"][name].as_str().ok_or_else(identity::denied);
                let expires = chrono::DateTime::parse_from_rfc3339(read("expiresAt")?)
                    .map_err(unavailable)?
                    .timestamp_millis();
                Ok(Self {
                    id: read("id")?.into(),
                    user: read("userId")?.into(),
                    organization: None,
                    expires,
                })
            })
            .transpose()
    }
}
