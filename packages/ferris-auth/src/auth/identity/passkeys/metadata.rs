//! Never serialize the Rust credential object stored in publicKey.
use super::*;
use crate::storage::Connection;
pub(super) async fn read(adapter: Adapter, db: &Connection, user: &str) -> libsql::Result<Vec<Value>> {
    let mut rows = adapter.query(db, Operation::Passkeys(Op::Metadata(user))).await?;
    let mut out = vec![];
    while let Some(row) = rows.next().await? {
        let created = row
            .get::<Option<i64>>(8)?
            .map(|ms| {
                chrono::DateTime::from_timestamp_millis(ms)
                    .map(|t| t.to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
                    .ok_or(libsql::Error::InvalidColumnType)
            })
            .transpose()?;
        out.push(json!({
            "userId":user, "id":row.get::<String>(0)?, "name":row.get::<Option<String>>(1)?,
            "credentialID":row.get::<String>(2)?, "counter":row.get::<i64>(3)?,
            "deviceType":row.get::<String>(4)?, "backedUp":row.get::<i64>(5)?!=0,
            "transports":row.get::<Option<String>>(6)?,"aaguid":row.get::<Option<String>>(7)?,
            "createdAt":created
        }));
    }
    Ok(out)
}
