use auth_core::storage::passkeys::Op::{self, *};
use libsql::{Result, Value, params};
pub(crate) fn build(op: Op<'_>) -> Result<(String, Vec<Value>)> {
    match op {
        User(n, t) => bind!(
            "SELECT id FROM user WHERE username=? AND EXISTS(SELECT 1 FROM human_member
             WHERE userId=user.id) AND (banned=0 OR banExpires<=?)",
            n,
            t
        ),
        Load(u) => bind!("SELECT publicKey FROM passkey WHERE userId=? LIMIT 10", u),
        Add(r) => add(r, Default::default()),
        Enroll(r, details) => add(r, details),
        Metadata(u) => bind!(
            "SELECT id,name,credentialID,counter,deviceType,backedUp,transports,aaguid,createdAt FROM passkey WHERE userId=? ORDER BY createdAt,id",
            u
        ),
        Rename(u, id, name) => bind!(
            "UPDATE passkey SET name=? WHERE userId=? AND id=?",
            name,
            u,
            id
        ),
        List(u) => bind!(
            "SELECT id,createdAt FROM passkey WHERE userId=? ORDER BY createdAt",
            u
        ),
        Revoke(u, id) => bind!("DELETE FROM passkey WHERE userId=? AND id=?", u, id),
        Advance {
            key,
            counter,
            backed,
            user,
            credential,
        } => bind!(
            "UPDATE passkey SET publicKey=?1,counter=?2,backedUp=?3 WHERE userId=?4 AND
             credentialID=?5 AND (counter<?2 OR (counter=0 AND ?2=0))",
            key,
            counter,
            backed as i64,
            user,
            credential
        ),
        Prune(t) => bind!(
            "DELETE FROM verification WHERE identifier='auth-passkey' AND expiresAt<=?",
            t
        ),
        Start(id, v, e, t) => bind!(
            "INSERT INTO verification(id,identifier,value,expiresAt,createdAt,updatedAt)
             VALUES(?,'auth-passkey',?,?,?,?)",
            id,
            v,
            e,
            t,
            t
        ),
        Take(h, t) => bind!(
            "DELETE FROM verification WHERE identifier='auth-passkey' AND
             json_extract(value,'$.handle')=? AND expiresAt>? RETURNING value",
            h,
            t
        ),
    }
}

use auth_core::storage::passkeys::{Details, Registration};
fn add(r: Registration<'_>, d: Details<'_>) -> Result<(String, Vec<Value>)> {
    bind!(
            "INSERT INTO
             passkey(id,userId,publicKey,credentialID,counter,deviceType,backedUp,createdAt,name,transports,aaguid)
             SELECT ?1,?2,?3,?4,?5,?6,?7,?8,?10,?11,?12 WHERE EXISTS(SELECT 1 FROM eligible_session
             WHERE allowedFrom<=?8 AND userId=?2 AND id=?9 AND expiresAt>?8) AND (SELECT
             count(*) FROM passkey WHERE userId=?2)<10",
            r.id,
            r.user,
            r.key,
            r.credential,
            r.counter,
            r.device,
            r.backed as i64,
            r.now,
            r.session,
            d.name,
            d.transports,
            d.aaguid
        )
}
