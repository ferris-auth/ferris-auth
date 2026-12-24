use super::*;

pub(super) struct Current {
    pub id: String,
    pub user: String,
    pub organization: Option<String>,
    pub expires: i64,
}

impl Current {
    pub async fn read(
        auth: &Auth,
        db: &Connection,
        headers: &axum::http::HeaderMap,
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
