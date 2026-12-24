use auth_core::storage::factors::Op::{self, *};
use libsql::{Result, Value, params};
mod challenge;
pub(crate) fn build(op: Op<'_>) -> Result<(String, Vec<Value>)> {
    match op {
        Enroll {
            id,
            user,
            secret,
            codes,
        } => bind!(
            "INSERT INTO twoFactor(id,userId,secret,backupCodes,verified,failedVerificationCount)
             VALUES(COALESCE((SELECT id FROM twoFactor WHERE userId=?2),?1),?2,?3,?4,0,0)
             ON CONFLICT(id) DO UPDATE SET
             secret=excluded.secret,backupCodes=excluded.backupCodes WHERE userId=?2 AND verified=0",
            id,
            user,
            secret,
            codes
        ),
        Pending(u, s, t) => bind!(
            "INSERT INTO factor_state(userId,pendingSession,pendingUntil) VALUES(?,?,?) ON
             CONFLICT(userId) DO UPDATE SET
             pendingSession=excluded.pendingSession,pendingUntil=excluded.pendingUntil",
            u,
            s,
            t
        ),
        Load(u, t, s) => bind!(
            "SELECT secret,backupCodes,lastStep FROM twoFactor JOIN factor_state
             USING(userId) WHERE userId=?1 AND (lockedUntil IS NULL OR lockedUntil<=?2) AND
             ((verified=1 AND ?3 IS NULL) OR (verified=0 AND pendingSession=?3 AND
             pendingUntil>?2 AND EXISTS(SELECT 1 FROM eligible_session WHERE allowedFrom<=?2
             AND id=?3 AND userId=?1 AND expiresAt>?2)))",
            u,
            t,
            s
        ),
        Failure(t, u) => bind!(
            "UPDATE twoFactor SET failedVerificationCount=(failedVerificationCount+1)%5,
             lockedUntil=CASE WHEN failedVerificationCount>=4 THEN ? ELSE NULL END WHERE
             userId=?",
            t,
            u
        ),
        Advance(t, u) => bind!(
            "UPDATE factor_state SET lastStep=?,pendingSession=NULL,pendingUntil=NULL WHERE
             userId=?",
            t,
            u
        ),
        Rotate(c, u) => bind!(
            "UPDATE twoFactor SET backupCodes=? WHERE userId=? AND verified=1", c, u
        ),
        Verify(c, u) => bind!(
            "UPDATE twoFactor SET backupCodes=?,failedVerificationCount=0,
             lockedUntil=NULL,verified=1 WHERE userId=?",
            c,
            u
        ),
        Session(s, u) => bind!(
            "INSERT INTO factor_session(sessionId,userId) VALUES(?,?)",
            s,
            u
        ),
        Otp(c) => challenge::build(c),
        ClearProofs(u) => bind!("DELETE FROM factor_session WHERE userId=?", u),
        Remove(u) => bind!("DELETE FROM twoFactor WHERE userId=?", u),
        Disable(t, u) => bind!(
            "UPDATE user SET twoFactorEnabled=0,updatedAt=? WHERE id=?",
            t,
            u
        ),
        Enable(t, u) => bind!(
            "UPDATE user SET twoFactorEnabled=1,updatedAt=? WHERE id=?",
            t,
            u
        ),
    }
}
