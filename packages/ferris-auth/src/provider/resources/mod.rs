use super::*;
use axum::extract::Path;
mod change;
mod link;
mod read;
mod record;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceAction<'a> {
    List,
    Read,
    Create,
    Update,
    Delete,
    Link(&'a str),
    Unlink(&'a str),
}
/// Called on the live account with the decoded resource identifier.
/// List checks use None first and require Read for every returned resource.
pub type ResourcePolicy = fn(&Account, ResourceAction<'_>, Option<&str>) -> bool;

impl Service {
    /// Explicit issuer administration. Ordinary tool permission never grants it.
    pub fn resource_privileges(mut self, policy: ResourcePolicy) -> Self {
        self.resources = Some(policy);
        self
    }
}

pub(super) fn routes(r: Router<Arc<Server>>) -> Router<Arc<Server>> {
    r.route(
        "/api/auth/admin/oauth2/resources",
        get(read::list).post(change::create),
    )
    .route(
        "/api/auth/admin/oauth2/resources/{identifier}",
        get(read::get_one)
            .patch(change::update)
            .delete(change::remove),
    )
    .route(
        "/api/auth/admin/oauth2/resources/{identifier}/clients/{client_id}",
        post(link::add).delete(link::remove),
    )
}

async fn admin(
    s: &Server,
    h: &HeaderMap,
    action: ResourceAction<'_>,
    resource: Option<&str>,
    op: impl AsyncFnOnce(&Connection, &Account) -> Result<Response>,
) -> Result<Response> {
    if !matches!(action, ResourceAction::Read | ResourceAction::List) {
        origin(h, &s.origin)?;
    }
    let db = s.connection()?;
    db::run(&db, async |tx| {
        let denied = || StatusCode::UNAUTHORIZED.into_response();
        let Ok(a) = s.browser_account(tx, h).await else {
            return Ok(denied());
        };
        if !s.resources.ok_or(Denied)?(&a, action, resource) {
            return Ok(denied());
        }
        op(tx, &a).await
    })
    .await
}

fn absent(what: &str, key: &str) -> Response {
    (
        StatusCode::NOT_FOUND,
        Json(json!({"error":"not_found",
        "error_description":format!("{what} {key} not found")})),
    )
        .into_response()
}
