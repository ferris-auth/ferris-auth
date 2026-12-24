use super::*;

pub(super) fn build(managed: bool, name: &str, now: i64) -> Result<(String, Vec<Value>)> {
    bind!(
        format!(
            "SELECT {FIELDS},a.password FROM {} u JOIN account a ON a.userId=u.id
             WHERE u.username=?1 AND u.id IN (SELECT userId FROM human_member)
             AND u.role IN ('user','admin','superadmin')
             AND (u.banned=0 OR u.banExpires<=?2 OR ?3=1)
             AND a.providerId='credential' AND a.accountId=u.id",
            users(managed)
        ),
        name,
        now,
        i64::from(!managed)
    )
}
