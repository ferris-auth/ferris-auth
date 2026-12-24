use super::*;
pub(crate) fn routes(p: &auth_core::Registry) -> Router<Arc<Auth>> {
    let mut api = Router::new();
    for path in [
        "/organization/list",
        "/organization/list-user-invitations",
        "/organization/get-invitation",
        "/organization/get-organization",
        "/organization/get-full-organization",
        "/organization/list-invitations",
        "/organization/get-active-member",
        "/organization/get-active-member-role",
        "/organization/list-members",
        "/organization/list-team-members",
        "/organization/list-user-teams",
        "/organization/list-teams",
        "/api-key/list",
        "/api-key/get",
    ] {
        if enabled(p, path) {
            api = api.route(path, get(dispatch));
        }
    }
    for path in [
        "/organization/create",
        "/organization/invite-member",
        "/organization/cancel-invitation",
        "/organization/accept-invitation",
        "/organization/reject-invitation",
        "/organization/update",
        "/organization/delete",
        "/organization/set-active",
        "/organization/set-active-team",
        "/organization/leave",
        "/organization/update-member-role",
        "/organization/has-permission",
        "/organization/check-slug",
        "/organization/remove-team",
        "/organization/create-team",
        "/organization/update-team",
        "/organization/add-team-member",
        "/organization/remove-team-member",
        "/organization/remove-member",
        "/api-key/create",
        "/api-key/update",
        "/api-key/delete",
    ] {
        if enabled(p, path) {
            api = api.route(path, post(dispatch));
        }
    }
    api
}
fn enabled(p: &auth_core::Registry, path: &str) -> bool {
    if path == "/organization/set-active-team" {
        p.teams() && p.active_teams()
    } else if path.starts_with("/api-key/") {
        p.has("api-key")
    } else if path.contains("team") {
        p.teams()
    } else {
        p.has("organization")
    }
}
