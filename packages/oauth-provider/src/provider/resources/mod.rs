use super::*;
use crate::storage::Source;
mod change;
mod link;
pub(super) use link::{insert as insert_link, require_active};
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

/// Server-only operations. Supply decoded resource identifiers and
/// the original session headers, never a caller-selected user ID.
pub enum ResourceCommand {
    List,
    Read(String),
    Create(Value),
    Update(String, Value),
    Delete(String),
    Link(String, String),
    Unlink(String, String),
}
impl Service {
    pub async fn manage_resource(
        &self,
        source: &impl Source,
        headers: &HeaderMap,
        request: ResourceCommand,
    ) -> Response {
        use ResourceCommand::*;
        let connection = source.auth_connection();
        let ctx = Context {
            service: self,
            db: &connection,
            headers,
        };
        match request {
            List => read::list(ctx).await,
            Read(key) => read::get_one(ctx, key).await,
            Create(body) => change::create(ctx, body).await,
            Update(key, body) => change::update(ctx, key, body).await,
            Delete(key) => change::remove(ctx, key).await,
            Link(key, client) => link::add(ctx, key, client).await,
            Unlink(key, client) => link::remove(ctx, key, client).await,
        }
        .into_response()
    }
}
#[derive(Clone, Copy)]
struct Context<'a> {
    service: &'a Service,
    db: &'a Connection,
    headers: &'a HeaderMap,
}

async fn admin(
    ctx: Context<'_>,
    action: ResourceAction<'_>,
    resource: Option<&str>,
    op: impl AsyncFnOnce(&Connection, &Account) -> Result<Response>,
) -> Result<Response> {
    let Context {
        service: s,
        db,
        headers: h,
    } = ctx;
    if !matches!(action, ResourceAction::Read | ResourceAction::List) {
        origin(h, &s.origin)?;
    }
    db::run(db, async |tx| {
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
