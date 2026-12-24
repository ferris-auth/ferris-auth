use auth_core::storage::factors::Challenge::{self, *};
use libsql::{Result, Value, params};

pub(super) fn build(op: Challenge<'_>) -> Result<(String, Vec<Value>)> {
    match op {
        Prune(k, t) => bind!(
            "DELETE FROM verification WHERE identifier=? OR
             ((identifier LIKE '2fa-otp-%' OR identifier LIKE '2fa-flow-%') AND expiresAt<=?)",
            k,
            t
        ),
        Clear(prefix) => bind!("DELETE FROM verification WHERE identifier LIKE ?", prefix),
        Put {
            id,
            key,
            value,
            expires,
            now,
        } => bind!(
            "INSERT INTO verification(id,identifier,value,expiresAt,createdAt,updatedAt)
             VALUES(?,?,?,?,?,?)",
            id,
            key,
            value,
            expires,
            now,
            now
        ),
        Sent(id, k, v, t) => bind!(
            "UPDATE verification SET value=?1,updatedAt=?2 WHERE id=?3
             AND identifier=?4 AND expiresAt>?2 AND value='pending'",
            v,
            t,
            id,
            k
        ),
        Find(id) => bind!(
            "SELECT identifier,value,expiresAt FROM verification WHERE id=?
             AND identifier LIKE '2fa-flow-%'",
            id
        ),
        Take(k) => bind!(
            "DELETE FROM verification WHERE identifier=? AND value<>'pending'
             RETURNING id,value,expiresAt",
            k
        ),
    }
}
