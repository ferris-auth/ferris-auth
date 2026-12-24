use super::{Session, SessionResponse, User};
use crate::adapters::Fields;
use libsql::Result;
pub(super) mod unselected;
pub(super) mod advisory_team;

pub(super) fn read_user(r: &mut Fields) -> Result<User> {
    let id = r.text("id")?;
    let name = r.text("name")?;
    let email = r.text("email")?;
    let email_verified = r.flag("emailVerified")?;
    let role = r.text("role")?;
    if !matches!(role.as_str(), "user" | "admin" | "superadmin") {
        return Err(libsql::Error::InvalidColumnType);
    }
    let username = r.text("username")?;
    let two_factor_enabled = r.flag("twoFactorEnabled")?;
    let display_username = r
        .optional_text("displayUsername")?
        .unwrap_or_else(|| username.clone());
    Ok(User {
        id,
        name,
        email,
        email_verified,
        role,
        username,
        two_factor_enabled,
        display_username,
        created_at: timestamp(r.ms("createdAt")?),
        updated_at: timestamp(r.ms("updatedAt")?),
        image: r.optional_text("image")?,
        banned: r.flag("banned")?,
        ban_reason: r.optional_text("banReason")?,
        ban_expires: r.optional_ms("banExpires")?.map(timestamp),
    })
}

pub(super) fn read_session(r: &mut Fields) -> Result<SessionResponse> {
    let user = read_user(r)?;
    let session = Session {
        id: r.text("sessionId")?,
        user_id: user.id.clone(),
        expires_at: r.ms("expiresAt")?,
        active_organization_id: r.text("activeOrganizationId")?,
        home: r.flag("home")?,
        created_at: timestamp(r.ms("sessionCreated")?),
        updated_at: timestamp(r.ms("sessionUpdated")?),
        ip_address: r.optional_text("ipAddress")?.unwrap_or_default(),
        user_agent: r.optional_text("userAgent")?.unwrap_or_default(),
        active_team_id: None,
        impersonated_by: None,
    };
    Ok(SessionResponse { user, session })
}

fn timestamp(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms)
        .expect("checked database date")
        .to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}
pub(super) fn date<S: serde::Serializer>(ms: &i64, s: S) -> std::result::Result<S::Ok, S::Error> {
    s.serialize_str(&timestamp(*ms))
}
