use super::*;
use crate::adapters::{Adapter, Operation::Admin};
use auth_core::storage::admin::{Op, Plan};
fn date(ms: i64) -> libsql::Result<String> {
    chrono::DateTime::from_timestamp_millis(ms)
        .map(|d| d.to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
        .ok_or_else(|| libsql::Error::InvalidColumnType)
}
fn project(r: crate::storage::Row) -> libsql::Result<Value> {
    // This schema has no phone enrollment. Never infer a verified number.
    Ok(json!({
        "id":r.get::<String>(0)?,"name":r.get::<String>(1)?,
        "email":r.get::<String>(2)?,"emailVerified":r.get::<i64>(3)?!=0,
        "image":r.get::<Option<String>>(4)?,"createdAt":date(r.get(5)?)?,
        "updatedAt":date(r.get(6)?)?,"username":r.get::<Option<String>>(7)?,
        "displayUsername":r.get::<Option<String>>(8)?,
        "phoneNumber":null,"phoneNumberVerified":false,
        "role":r.get::<String>(9)?,"banned":r.get::<i64>(10)?!=0,
        "banReason":r.get::<Option<String>>(11)?,
        "banExpires":r.get::<Option<i64>>(12)?.map(date).transpose()?,
        "twoFactorEnabled":r.get::<i64>(13)?!=0
    }))
}
pub(super) async fn fetch(
    adapter: Adapter,
    db: &Connection,
    q: Plan,
    one: bool,
) -> libsql::Result<Option<Value>> {
    let mut rows = adapter.query(db, Admin(Op::Users(&q))).await?;
    if one {
        return rows.next().await?.map(project).transpose();
    }
    let mut users = Vec::new();
    while let Some(row) = rows.next().await? {
        users.push(project(row)?)
    }
    drop(rows);
    let total = adapter
        .query(db, Admin(Op::Count(&q)))
        .await?
        .next()
        .await?
        .ok_or(libsql::Error::QueryReturnedNoRows)?
        .get::<i64>(0)?;
    let mut out = json!({"users":users,"total":total});
    if q.limit > 0 {
        out["limit"] = json!(q.limit)
    }
    if q.offset > 0 {
        out["offset"] = json!(q.offset)
    }
    Ok(Some(out))
}

pub(in crate::auth) fn session_row(r: crate::storage::Row, teams: bool) -> libsql::Result<Value> {
    let mut out = json!({
        "id":r.get::<String>(0)?, "userId":r.get::<String>(1)?,
        "createdAt":date(r.get(2)?)?, "updatedAt":date(r.get(3)?)?, "expiresAt":date(r.get(4)?)?,
        "ipAddress":r.get::<Option<String>>(5)?, "userAgent":r.get::<Option<String>>(6)?,
        "impersonatedBy":r.get::<Option<String>>(7)?, "activeOrganizationId":r.get::<Option<String>>(8)?
    });
    if teams {
        out["activeTeamId"] = json!(r.get::<Option<String>>(9)?);
    }
    Ok(out)
}
