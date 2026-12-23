//! Explicit integration for a host that owns schema, bootstrap and resource ACLs.
use super::*;
use libsql::Connection;

pub(crate) async fn validate(db: &Database, adapter: crate::adapters::Adapter) -> io::Result<()> {
    let c = db.connect().map_err(io::Error::other)?;
    for sql in [
        "SELECT u.id,u.username,u.displayUsername,u.twoFactorEnabled,u.banned,u.banExpires,
         u.role,a.password,a.providerId,a.accountId FROM user u JOIN account a ON a.userId=u.id LIMIT 0",
        "SELECT m.home,s.home,s.allowedFrom,s.activeOrganizationId,s.expiresAt,s.token
         FROM human_member m JOIN eligible_session s ON m.userId=s.userId LIMIT 0",
        "SELECT f.sessionId,t.secret,t.backupCodes,r.pendingSession,p.credentialID,v.identifier
         FROM factor_session f,twoFactor t,factor_state r,passkey p,verification v LIMIT 0",
    ] {
        probe(&c,sql).await?;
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

async fn probe(db: &Connection, sql: &str) -> io::Result<()> {
    db.query(sql, ())
        .await
        .map_err(io::Error::other)?
        .next()
        .await
        .map_err(io::Error::other)?;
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
