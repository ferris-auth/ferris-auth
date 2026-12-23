use super::*;
use crate::auth::cookie::{digest, random_token};

pub(super) async fn start(
    db: &Connection,
    options: Value,
    state: Value,
) -> AuthResult<Json<Value>> {
    let handle = random_token();
    let now = now_millis();
    db.execute(
        "DELETE FROM verification WHERE identifier='auth-passkey' AND expiresAt<=?",
        [now],
    )
    .await
    .map_err(unavailable)?;
    db.execute(
        "INSERT INTO verification(id,identifier,value,expiresAt,createdAt,updatedAt)
        VALUES(?,'auth-passkey',?,?,?,?)",
        params![
            id(),
            json!({"handle":digest(&handle),"state":state}).to_string(),
            now + 120000,
            now,
            now
        ],
    )
    .await
    .map_err(unavailable)?;
    Ok(Json(
        json!({"handle":handle,"options":options["publicKey"]}),
    ))
}

pub(super) async fn take(db: &Connection, handle: &str) -> AuthResult<Value> {
    if handle.len() != 43 {
        return Err(denied());
    }
    let row = db
        .query(
            "DELETE FROM verification WHERE identifier='auth-passkey'
       AND json_extract(value,'$.handle')=? AND expiresAt>? RETURNING value",
            params![digest(handle), now_millis()],
        )
        .await
        .map_err(unavailable)?
        .next()
        .await
        .map_err(unavailable)?
        .ok_or_else(denied)?;
    let data: String = row.get(0).map_err(unavailable)?;
    let value: Value = serde_json::from_str(&data).map_err(unavailable)?;
    Ok(value["state"].clone())
}
