use super::*;
use crate::auth::cookie::{digest, random_token};

pub(super) async fn start(
    adapter: Adapter,
    db: &Connection,
    options: Value,
    state: Value,
) -> AuthResult<Json<Value>> {
    let handle = random_token();
    let now = now_millis();
    adapter
        .execute(db, Operation::Passkeys(Op::Prune(now)))
        .await
        .map_err(unavailable)?;
    adapter
        .execute(
            db,
            Operation::Passkeys(Op::Start(
                &id(),
                &json!({"handle":digest(&handle),"state":state}).to_string(),
                now + 120000,
                now,
            )),
        )
        .await
        .map_err(unavailable)?;
    Ok(Json(
        json!({"handle":handle,"options":options["publicKey"]}),
    ))
}

pub(super) async fn take(adapter: Adapter, db: &Connection, handle: &str) -> AuthResult<Value> {
    if handle.len() != 43 {
        return Err(denied());
    }
    let row = adapter
        .query(
            db,
            Operation::Passkeys(Op::Take(&digest(handle), now_millis())),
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
