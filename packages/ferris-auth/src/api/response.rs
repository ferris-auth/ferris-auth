use super::*;

pub(super) fn api_error(e: ApiError) -> Response {
    (
        StatusCode::from_u16(e.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        Json(json!({"code":e.code,"message":e.message()})),
    )
        .into_response()
}
pub(super) fn organization_advisory_route(path: &str) -> bool {
    matches!(
        path,
        "/organization/set-active-team" | "/organization/list-team-members"
    )
}
