use super::*;
pub(super) async fn load(
    auth: &Auth,
    tx: &Connection,
    user: &str,
    now: i64,
    session: Option<&str>,
) -> AuthResult<(Zeroizing<Vec<u8>>, String, i64)> {
    let keys = auth.identity.advanced()?.keys.as_ref().ok_or_else(denied)?;
    let row = auth
        .adapter
        .query(tx, Operation::Factors(Op::Load(user, now, session)))
        .await
        .map_err(unavailable)?
        .next()
        .await
        .map_err(unavailable)?
        .ok_or_else(denied)?;
    let blob = match row.get_value(0).map_err(unavailable)? {
        libsql::Value::Blob(v) => v,
        libsql::Value::Text(value) => crate::native_sqlite::ciphertext(&value).ok_or_else(denied)?,
        _ => return Err(denied()),
    };
    let saved: String = row.get(1).map_err(unavailable)?;
    let last: i64 = row.get(2).map_err(unavailable)?;
    drop(row);
    let secret = keys.open(Store::Totp, user, &blob).map_err(unavailable)?;
    Ok((secret, saved, last))
}
