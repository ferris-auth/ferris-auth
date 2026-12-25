use super::*;

pub(super) fn query(managed: bool, name: &str, now: Option<i64>) -> Result<(String, Vec<Value>)> {
    let eligibility = if now.is_some() {
        HUMAN
    } else {
        "u.id IN (SELECT userId FROM human_member) AND u.role IN ('user','admin','superadmin')"
    };
    let sql = format!(
        "SELECT {FIELDS},a.password FROM {} u
         JOIN account a ON a.userId=u.id WHERE u.username=?1 AND {eligibility}
         AND a.providerId='credential' AND a.accountId=u.id",
        users(managed)
    );
    match now {
        Some(now) => bind!(sql, name, now),
        None => bind!(sql, name),
    }
}
