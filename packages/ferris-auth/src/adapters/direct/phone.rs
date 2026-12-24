use auth_core::storage::phone::Op::{self, *};
use libsql::{Result, Value, params};
pub(crate) fn build(op: Op<'_>) -> Result<(String, Vec<Value>)> {
    match op {
        Eligible(n) => bind!(
            "SELECT id FROM user u WHERE phoneNumber=? AND phoneNumberVerified=1
             AND role='user' AND banned=0 AND twoFactorEnabled=0
             AND NOT EXISTS(SELECT 1 FROM member m WHERE m.userId=u.id AND m.role IS NOT 'member')",
            n
        ),
        Now => Ok((
            "SELECT CAST(unixepoch('subsec')*1000 AS INTEGER)".into(),
            vec![],
        )),
        Charge {
            bucket,
            at,
            since,
            cap,
        } => bind!(
            "INSERT INTO phone_rate(bucket,at) SELECT ?1,?2
             WHERE (SELECT count(*) FROM phone_rate WHERE bucket=?1 AND at>?3)<?4",
            bucket,
            at,
            since,
            cap
        ),
        PruneRate(t) => bind!("DELETE FROM phone_rate WHERE at<=?", t),
        PruneOtp(t) => bind!("DELETE FROM phone_otp WHERE expires<=?", t),
        Store {
            user,
            id,
            digest,
            expires,
        } => bind!(
            "INSERT OR REPLACE INTO phone_otp(userId,id,digest,expires) VALUES(?,?,?,?)",
            user,
            id,
            digest,
            expires
        ),
        Delete(id) => bind!("DELETE FROM phone_otp WHERE id=?", id),
        Sent(id, t) => bind!(
            "UPDATE phone_otp SET sent=1 WHERE id=? AND expires>?",
            id,
            t
        ),
        Load(u) => bind!(
            "SELECT id,digest,expires,attempts FROM phone_otp
             WHERE userId=? AND sent=1",
            u
        ),
        Attempt(id) => bind!("UPDATE phone_otp SET attempts=attempts+1 WHERE id=?", id),
    }
}
