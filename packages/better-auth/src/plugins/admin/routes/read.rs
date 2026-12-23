use super::*;
use query::Plan;
const FIELDS: &str = "id,name,email,emailVerified,image,createdAt,updatedAt,
 username,displayUsername,role,banned,banReason,banExpires,twoFactorEnabled";

fn date(ms: i64) -> libsql::Result<String> {
    chrono::DateTime::from_timestamp_millis(ms)
        .map(|d| d.to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
        .ok_or_else(|| libsql::Error::InvalidColumnType)
}
fn project(r: libsql::Row) -> libsql::Result<Value> {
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
pub(super) async fn fetch(db: &Connection, q: Plan, one: bool) -> libsql::Result<Option<Value>> {
    let clause = format!("FROM auth_user WHERE {}", q.predicate);
    let mut sql = format!("SELECT {FIELDS} {clause} ORDER BY {}", q.sort);
    if q.limit > 0 {
        sql.push_str(&format!(" LIMIT {} OFFSET {}", q.limit, q.offset))
    }
    let mut rows = db.query(&sql, q.values.clone()).await?;
    if one {
        return rows.next().await?.map(project).transpose();
    }
    let mut users = Vec::new();
    while let Some(row) = rows.next().await? {
        users.push(project(row)?)
    }
    drop(rows);
    let total = db
        .query(&format!("SELECT count(*) {clause}"), q.values)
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
