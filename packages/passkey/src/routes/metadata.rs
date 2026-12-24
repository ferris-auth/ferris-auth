//! Never serialize the credential object stored in publicKey.
use super::*;

pub(super) async fn read<S: Storage>(store: &S, db: &S::Db, user: &str) -> AuthResult<Vec<Value>> {
    let mut keys = store.read(db, Op::Metadata(user), decode).await?;
    for key in &mut keys {
        key["userId"] = json!(user);
    }
    Ok(keys)
}

fn decode(row: &dyn Row) -> AuthResult<Value> {
    let required = || unavailable(());
    let created = row
        .number(8)?
        .map(|ms| {
            chrono::DateTime::from_timestamp_millis(ms)
                .map(|t| t.to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
                .ok_or_else(required)
        })
        .transpose()?;
    Ok(json!({
        "id":store::first_text(row)?, "name":row.text(1)?,
        "credentialID":row.text(2)?.ok_or_else(required)?,
        "counter":row.number(3)?.ok_or_else(required)?,
        "deviceType":row.text(4)?.ok_or_else(required)?,
        "backedUp":row.number(5)?.ok_or_else(required)?!=0,
        "transports":row.text(6)?, "aaguid":row.text(7)?,
        "createdAt":created
    }))
}
