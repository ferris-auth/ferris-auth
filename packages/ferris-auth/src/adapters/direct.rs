//! Default libSQL statements. All interpolated identifiers are fixed here.
use super::Operation::{self, *};
use libsql::{Result, Value, params};

const FIELDS: &str = "u.id,u.name,u.email,u.emailVerified,u.role,u.username,u.twoFactorEnabled,
 u.displayUsername,u.createdAt,u.updatedAt,u.image,u.banned,u.banReason,u.banExpires";
const HUMAN: &str = "u.id IN (SELECT userId FROM human_member)
 AND u.role IN ('user','admin','superadmin') AND (u.banned=0 OR u.banExpires<=?2)";
fn users(managed: bool) -> &'static str {
    if managed { "user" } else { "auth_user" }
}

macro_rules! bind {
    ($sql:expr, $($arg:expr),+) => {
        Ok(($sql.into(),params![$($arg),+].into_iter().collect::<Result<Vec<_>>>()?))
    }
}

mod admin;
mod factors;
mod org;
mod passkeys;
mod phone;
mod system;
pub(super) fn build(op: Operation<'_>) -> Result<(String, Vec<Value>)> {
    match op {
        Admin(q) => admin::build(q),
        Factors(q) => factors::build(q),
        Passkeys(q) => passkeys::build(q),
        Phone(q) => phone::build(q),
        Org(q) => org::build(q),
        Keys(q) => auth_api_key::direct::build(q),
        System(q) => system::build(q),
        Login(m, name, t) => bind!(
            format!(
                "SELECT {FIELDS},a.password FROM {} u
         JOIN account a ON a.userId=u.id WHERE u.username=?1 AND {HUMAN}
         AND a.providerId='credential' AND a.accountId=u.id",
                users(m)
            ),
            name,
            t
        ),
        ById(m, id, t) => bind!(
            format!(
                "SELECT {FIELDS} FROM {} u WHERE u.id=?1 AND {HUMAN}",
                users(m)
            ),
            id,
            t
        ),
        Preferred(id) => bind!(
            "SELECT organizationId,home FROM human_member WHERE userId=?
         ORDER BY home DESC,createdAt,id LIMIT 1",
            id
        ),
        Credential(id) => bind!(
            "SELECT password FROM account WHERE providerId='credential'
         AND userId=?1 AND accountId=?1",
            id
        ),
        Lookup(m, d, t) => bind!(
            format!(
                "SELECT {FIELDS},s.id AS sessionId,s.expiresAt,
         s.activeOrganizationId,s.home,s.createdAt AS sessionCreated,s.updatedAt AS sessionUpdated,
         s.ipAddress,s.userAgent FROM eligible_session s JOIN {} u ON u.id=s.userId
         WHERE s.token=?1 AND s.expiresAt>?2 AND s.allowedFrom<=?2",
                users(m)
            ),
            d,
            t
        ),
        Issue(m, s) => bind!(
            format!(
                "INSERT INTO session (id,userId,token,expiresAt,userAgent,
         createdAt,updatedAt,activeOrganizationId) SELECT ?1,?2,?3,?4,?5,?6,?6,?8 FROM {}
         WHERE id=?2 AND role IN ('user','admin','superadmin') AND twoFactorEnabled=?7
         AND (banned=0 OR banExpires<=?6) AND id IN
         (SELECT userId FROM human_member WHERE organizationId=?8)",
                users(m)
            ),
            s.id,
            s.user,
            s.digest,
            s.expires,
            s.agent,
            s.now,
            s.mfa as i64,
            s.organization
        ),
        Expire(t, prev) => bind!("DELETE FROM session WHERE expiresAt<=? OR token=?", t, prev),
        Logout(d) => bind!("DELETE FROM session WHERE token=?", d),
        RevokeOthers(user, keep) => {
            bind!("DELETE FROM session WHERE userId=? AND id<>?", user, keep)
        }
        Password {
            user,
            keep,
            old,
            new,
            now,
        } => bind!(
            "UPDATE account SET password=?1,updatedAt=?2
         WHERE providerId='credential' AND userId=?3 AND accountId=?3 AND password=?4
         AND EXISTS (SELECT 1 FROM eligible_session WHERE allowedFrom<=?2 AND id=?5
         AND userId=?3 AND expiresAt>?2)",
            new,
            now,
            user,
            old,
            keep
        ),
    }
}
