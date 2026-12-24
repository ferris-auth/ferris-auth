mod sql;
use auth_core::storage::keys::KeySort;
use auth_core::storage::keys::Op::{self, *};
use libsql::{params, Result, Value};
macro_rules! bind {
    ($sql:expr, $($arg:expr),+ $(,)?) => {
        Ok(($sql.into(),params![$($arg),+].into_iter().collect::<Result<Vec<_>>>()?))
    }
}
pub fn build(op: Op<'_>) -> Result<(String, Vec<Value>)> {
    match op {
        Actor(session, t) => bind!(sql::ACTOR, session, t),
        Role(user, org) => bind!(sql::ROLE, user, org),
        Create(k) => bind!(
            sql::CREATE,
            k.id,
            k.config,
            k.name,
            k.start,
            k.reference,
            k.digest,
            k.expires,
            k.now,
            k.now,
            k.permissions
        ),
        Scope(id, org, user) => bind!(sql::SCOPE, id, org, user),
        Delete(id, c, r, org, user) => bind!(sql::DELETE, id, c, r, org, user, user),
        Count(s) => bind!(format!("SELECT count(*) {}", sql::LIST),
            s.config, s.reference, s.organization, s.user),
        List(s, p) => {
            let col = match p.sort {
                KeySort::Id => "id",
                KeySort::Name => "name",
                KeySort::CreatedAt => "createdAt",
                KeySort::ExpiresAt => "expiresAt",
                KeySort::UpdatedAt => "updatedAt",
            };
            let dir = if p.descending { "DESC" } else { "ASC" };
            let nulls = if p.descending { "LAST" } else { "FIRST" };
            bind!(format!("SELECT apikey.id {} ORDER BY apikey.{col} {dir} NULLS {nulls}, apikey.id ASC LIMIT ? OFFSET ?", sql::LIST),
                s.config, s.reference, s.organization, s.user,
                p.limit.unwrap_or(i64::MAX), p.offset.unwrap_or(0))
        }
        Owned(id,c,r,org,user) => bind!(
            "SELECT apikey.id FROM apikey JOIN key_scope ON keyId=apikey.id WHERE apikey.id=? AND configId=? AND referenceId=? AND organizationId=? AND (configId='organization' OR issuerId=?)",id,c,r,org,user),
        Edit(id,name,disable,time)=> bind!(
            "UPDATE apikey SET name=COALESCE(?,name), enabled=CASE WHEN ? THEN 0 ELSE enabled END,updatedAt=? WHERE id=?",
            name,disable as i64,time,id),
        Expired(t)=>bind!("DELETE FROM apikey WHERE expiresAt<=?",t),
        Output(id) => bind!(sql::OUTPUT, id),
        Check(digest, c, org) => bind!(format!("{} {}", sql::CHECK, sql::AUTHORIZED), digest, c, org),
        PurgeExpired(id, digest, config, org, now) => bind!(
            format!("DELETE FROM apikey WHERE id=? AND enabled=1 AND expiresAt<=?
                     AND EXISTS(SELECT 1 {} AND k.id=apikey.id)", sql::AUTHORIZED),
            id, now, digest, config, org
        ),
        Inspect(id) => bind!(
            "SELECT metadata,refillAmount,refillInterval,lastRefillAt FROM apikey WHERE id=?", id),
        Configure { id, metadata, amount, interval, remaining } => bind!(
            "UPDATE apikey SET metadata=?,refillAmount=?,refillInterval=?,remaining=? WHERE id=? AND requestCount=0",
            metadata, amount, interval, remaining, id),
        Refill { id, amount, interval, last, remaining, now } => bind!(
            "UPDATE apikey SET remaining=?,lastRefillAt=? WHERE id=? AND refillAmount=? AND refillInterval=? AND lastRefillAt IS ? AND remaining=? AND enabled=1 AND expiresAt>?",
            amount, now, id, amount, interval, last, remaining, now),
        Debit {
            next,
            now,
            id,
            prior,
            remaining,
        } => bind!(
            "UPDATE apikey SET remaining=remaining-1,requestCount=?,lastRequest=?,updatedAt=? WHERE id=? AND requestCount=? AND remaining IS ? AND enabled=1 AND expiresAt>? AND (remaining IS NULL OR remaining>0)",
            next,
            now,
            now,
            id,
            prior,
            remaining,
            now
        ),
    }
}
