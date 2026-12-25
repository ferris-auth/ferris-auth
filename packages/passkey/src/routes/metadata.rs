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

// Management responses may include only the public COSE fields that registration
// exports. Both reads share the owner's transaction. Match by credential ID
// because the two queries have different orderings. Legacy metadata stays usable
// even when a stored key cannot be decoded by this version of webauthn-rs.
pub(super) async fn public<S: Storage>(
    store: &S,
    db: &S::Db,
    user: &str,
) -> AuthResult<Vec<Value>> {
    let mut rows = read(store, db, user).await?;
    if !rows.is_empty() {
        let keys = store
            .read(db, Op::Load(user), |row| {
                Ok(serde_json::from_str::<Passkey>(&store::first_text(row)?).ok())
            })
            .await?;
        for key in keys.into_iter().flatten() {
            let id = store::encoded(&key);
            if let Some(row) = rows.iter_mut().find(|r| r["credentialID"] == id) {
                row["publicKey"] = json!(encoding::public(&key)?);
            }
        }
    }
    Ok(rows)
}
