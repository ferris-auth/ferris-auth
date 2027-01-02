//! Explicit integration for a host that owns schema, bootstrap and resource ACLs.
use super::*;
use auth_core::storage::system::{Op, Probe};

pub(crate) async fn validate(db: &Database, adapter: crate::adapters::Adapter) -> io::Result<()> {
    let c = db.connect().map_err(io::Error::other)?;
    for source in [Probe::Identity, Probe::Session, Probe::Factors] {
        adapter
            .query(&c, crate::adapters::Operation::System(Op::Probe(source)))
            .await
            .map_err(io::Error::other)?
            .next()
            .await
            .map_err(io::Error::other)?;
    }
    // Exercise the selected adapter on the actual connection, even before
    // bootstrap. Empty strings cannot be issued as digests or usernames.
    use crate::adapters::Operation::*;
    for query in [Login(true, "", 0), Lookup(true, "", 0)] {
        adapter
            .one(&c, query, |_| {
                Err::<(), _>(libsql::Error::InvalidColumnType)
            })
            .await
            .map_err(|_| io::Error::other("Invalid managed identity projection"))?;
    }
    Ok(())
}

/// Produces a consumer wire response from an already-authorized session.
/// The callback receives serialized public user and session fields and
/// the session expiration in Unix milliseconds. It cannot grant access.
pub type SessionProjection = fn(
    user: serde_json::Value,
    session: serde_json::Value,
    expires_at_ms: i64,
) -> serde_json::Value;

/// Route and compatibility choices supplied by the consuming service.
#[derive(Clone, Copy)]
pub struct HostIdentity {
    pub project_session: SessionProjection,
    pub normalize_username: Option<fn(&str) -> Option<String>>,
    pub honor_sign_in_options: bool,
    pub legacy_passkey_routes: bool,
}

pub(super) fn body(
    project: SessionProjection,
    user: &User,
    session: &Session,
) -> serde_json::Value {
    project(
        serde_json::json!(user),
        serde_json::json!(session),
        session.expires_at,
    )
}

pub(crate) fn routes(
    db: Arc<Database>,
    c: crate::Config,
    p: auth_core::Registry,
    context: &'static str,
    identity_policy: HostIdentity,
    adapter: crate::adapters::Adapter,
) -> io::Result<(Router,crate::ServerApi)> {
    origin::validate(&c.origin)?;
    let h = HeaderValue::from_str(&c.origin).map_err(io::Error::other)?;
    let mut identity = identity::configure(c, &p)?;
    identity.set_context(context);
    let a = server::create(db, h, identity, p, Some(identity_policy), adapter);
    Ok((super::routes(a.clone()), server::ServerApi(a)))
}
