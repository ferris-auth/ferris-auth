mod sql;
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
        List(c, r, org, user) => bind!(sql::LIST, c, r, org, user),
        Output(id) => bind!(sql::OUTPUT, id),
        Check(digest, c, org) => bind!(sql::CHECK, digest, c, org),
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
