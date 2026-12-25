use super::*;
use axum::{http::header, response::IntoResponse};

/// Hydrate the new public session via the host's authoritative lookup. The
/// cookie is the only channel for the session token.
pub(super) async fn response(
    auth: &Auth,
    db: &Connection,
    mut issued: Response,
    registration: Option<Value>,
) -> AuthResult<Response> {
    let pair = issued
        .headers()
        .get(header::SET_COOKIE)
        .ok_or_else(denied)?
        .to_str()
        .map_err(unavailable)?
        .split(';')
        .next()
        .ok_or_else(denied)?;
    let mut request = HeaderMap::new();
    request.insert(header::COOKIE, pair.parse().map_err(unavailable)?);
    let session = lookup_on(db, &request, auth).await?.ok_or_else(denied)?;
    let mut body = registration.unwrap_or_else(|| json!({}));
    body["session"] = json!(session.session);
    body["user"] = json!(session.user);
    *issued.body_mut() = Json(body).into_response().into_body();
    issued.headers_mut().remove(header::CONTENT_LENGTH);
    Ok(issued)
}
