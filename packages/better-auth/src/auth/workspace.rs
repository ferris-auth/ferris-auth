use libsql::{Connection, params};
use uuid::Uuid;

pub(super) async fn bootstrap(db: &Connection, user: &str, now: i64) -> libsql::Result<()> {
    let org = Uuid::now_v7().to_string();
    db.execute(
        "INSERT INTO organization(id,name,slug,createdAt)
         VALUES(?,'Home','home',?)",
        params![org.as_str(), now],
    )
    .await?;
    db.execute(
        "INSERT INTO member(id,userId,organizationId,role,createdAt) VALUES(?,?,?,'owner',?)",
        params![Uuid::now_v7().to_string(), user, org.as_str(), now],
    )
    .await?;
    db.execute("UPDATE auth_install SET organizationId=?", [org])
        .await?;
    Ok(())
}

pub(super) async fn preferred(
    db: &Connection,
    user: &str,
) -> libsql::Result<Option<(String, bool)>> {
    db.query(
        "SELECT organizationId,home FROM human_member WHERE userId=?
              ORDER BY home DESC,createdAt,id LIMIT 1",
        [user],
    )
    .await?
    .next()
    .await?
    .map(|r| Ok((r.get(0)?, r.get::<i64>(1)? == 1)))
    .transpose()
}
