use super::{Fields, read_user, timestamp};
use crate::{
    adapters::{Adapter, Operation},
    auth::{cookie, now_millis, schema},
    storage::Connection,
};
use auth_core::{Registry, storage::system::Op};
use axum::http::HeaderMap;
use serde_json::{Value, json};

// This read never returns a scoped principal. A standalone layout has to
// enable it explicitly before a route may use it.
#[allow(
    dead_code,
    reason = "unselected standalone layout is a separate change"
)]
pub(in crate::auth) async fn read(
    adapter: Adapter,
    db: &Connection,
    plugins: &Registry,
    headers: &HeaderMap,
) -> libsql::Result<Option<Value>> {
    let Some(digest) = cookie::session_digest(headers) else {
        return Ok(None);
    };
    if !schema::plan::strict(plugins) {
        return Ok(None);
    }
    let query = Op::ReadUnselected {
        digest: &digest,
        now: now_millis(),
        teams: plugins.teams(),
        factors: plugins.has("two-factor"),
    };
    adapter.one(db, Operation::System(query), project).await
}

fn project(fields: &mut Fields) -> libsql::Result<Value> {
    let user = read_user(fields)?;
    Ok(json!({
        "session": {
            "id": fields.text("sessionId")?,
            "userId": user.id,
            "expiresAt": timestamp(fields.ms("expiresAt")?),
            "createdAt": timestamp(fields.ms("sessionCreated")?),
            "updatedAt": timestamp(fields.ms("sessionUpdated")?),
            "ipAddress": fields.optional_text("ipAddress")?.unwrap_or_default(),
            "userAgent": fields.optional_text("userAgent")?.unwrap_or_default(),
            "activeOrganizationId": null,
            "activeTeamId": null,
            "impersonatedBy": null,
            "home": false
        },
        "user": user
    }))
}
