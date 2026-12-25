use crate::{
    auth::{Auth, AuthResult, SessionResponse, unavailable},
    plugins::organization::team_hint,
};
use axum::{
    Json,
    response::{IntoResponse, Response},
};

pub(in crate::auth) async fn project(
    auth: &Auth,
    mut found: Option<SessionResponse>,
    advisory: bool,
) -> AuthResult<Response> {
    if advisory
        && auth.managed.is_none()
        && let Some(payload) = &mut found
        && payload.session.active_team_id.is_none()
    {
        let session = &mut payload.session;
        let db = auth.database.connect().map_err(unavailable)?;
        // This projection is used only by GET /get-session.
        session.active_team_id = team_hint(
            auth.adapter,
            &db,
            &session.id,
            &session.user_id,
            &session.active_organization_id,
        )
        .await
        .map_err(unavailable)?;
    }
    Ok(Json(found).into_response())
}
