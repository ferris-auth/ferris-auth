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
