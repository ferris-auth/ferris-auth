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

pub(super) fn body(user: &User, s: &Session) -> serde_json::Value {
    serde_json::json!({"user": {
        "id":user.id,"name":user.name,"email":user.email,"emailVerified":user.email_verified,
        "role":user.role,"username":user.username,"displayUsername":user.display_username,
        "twoFactorEnabled":user.two_factor_enabled
    },"session":{
        "id":s.id,"userId":s.user_id,"expiresAt":s.expires_at,"home":s.home,
        "activeOrganizationId":s.active_organization_id,"impersonatedBy":s.impersonated_by
    }})
}

pub(crate) fn routes(
    db: Arc<Database>,
    c: crate::Config,
    p: auth_core::Registry,
    context: &'static str,
    adapter: crate::adapters::Adapter,
) -> io::Result<Router> {
    origin::validate(&c.origin)?;
    let h = HeaderValue::from_str(&c.origin).map_err(io::Error::other)?;
    let mut identity = identity::configure(c, &p)?;
    identity.set_context(context);
    Ok(build(db, h, identity, p, true, adapter))
}
