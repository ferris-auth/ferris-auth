use super::*;
use crate::storage::Source;
mod endpoints;
mod metadata;
mod read;
mod write;
pub(super) use endpoints::routes;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClientAction {
    Read,
    List,
    Create,
    Update,
    Delete,
    AdminCreate,
    AdminUpdate,
}
/// Server policy gets the live account, action, target client ID and
/// proposed metadata. Listing requires both List and Read for each record.
pub type ClientPolicy = fn(&Account, ClientAction, Option<&str>, &Value) -> bool;

pub enum ManagedClient {
    Create(Value),
    Update { client_id: String, update: Value },
}
impl Service {
    /// Allow management of public PKCE client records within an organization.
    /// Registration alone never authorizes token issuance or resource access.
    pub fn client_privileges(mut self, policy: ClientPolicy) -> Self {
        self.clients = Some(policy);
        self
    }
    /// Attach the configured resource on server-only client creation.
    /// The live account must pass both create and resource link policies.
    pub fn admin_client_default_resource(mut self) -> Self {
        self.admin_default_resource = true;
        self
    }
    /// Server-only administrator requests use the same ownership checks.
    pub async fn manage_client(
        &self,
        source: &impl Source,
        h: &HeaderMap,
        cmd: ManagedClient,
    ) -> Response {
        let db = source.auth_connection();
        let (action, key, input) = match cmd {
            ManagedClient::Create(body) => (ClientAction::AdminCreate, None, body),
            ManagedClient::Update { client_id, update } => {
                (ClientAction::AdminUpdate, Some(client_id), update)
            }
        };
        run(self, &db, h, action, key.as_deref(), input)
            .await
            .into_response()
    }
}

async fn run(
    s: &Service,
    c: &Connection,
    h: &HeaderMap,
    action: ClientAction,
    key: Option<&str>,
    input: Value,
) -> Result<Response> {
    use ClientAction::*;
    if !matches!(action, Read | List) {
        origin(h, &s.origin)?;
    }
    let policy = s.clients.ok_or(Denied)?;
    let cl = s.client.as_ref().ok_or(Denied)?;
    db::run(c, async |tx| {
        let denied = || StatusCode::UNAUTHORIZED.into_response();
        let Ok(a) = s.browser_account(tx, h).await else {
            return Ok(denied());
        };
        if !policy(&a, action, key, &input) || key == Some(cl.id.as_str()) {
            return Ok(denied());
        }
        let org = &a.organization;
        if action == List {
            let items = read::all(tx, org, None).await?;
            let out: Vec<_> = items
                .into_iter()
                .filter(|v| policy(&a, Read, v["client_id"].as_str(), &Value::Null))
                .collect();
            return Ok(Json(out).into_response());
        }
        if matches!(action, Create | AdminCreate) {
            let admin = action == AdminCreate;
            let default = if admin && s.admin_default_resource {
                Some((s.resources.ok_or(Denied)?, &a))
            } else {
                None
            };
            return write::create(tx, org, input, cl, admin, default).await;
        }
        let key = key.ok_or(Denied)?;
        let Some(old) = read::all(tx, org, Some(key)).await?.pop() else {
            return Ok((
                StatusCode::NOT_FOUND,
                Json(json!({"error":"not_found","error_description":"client not found"})),
            )
                .into_response());
        };
        match action {
            Read => Ok(Json(old).into_response()),
            Update | AdminUpdate => {
                write::update(tx, org, old, input, cl, action == AdminUpdate).await
            }
            Delete => write::remove(tx, org, key).await,
            _ => Err(Denied),
        }
    })
    .await
}
