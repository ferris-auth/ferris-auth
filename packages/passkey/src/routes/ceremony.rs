use super::*;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Digest, Sha256};

fn digest(handle: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(handle.as_bytes()))
}

pub(super) async fn start<S: Storage>(
    store: &S,
    db: &S::Db,
    options: Value,
    state: Value,
) -> AuthResult<Json<Value>> {
    let handle = save(store, db, state).await?;
    Ok(Json(
        json!({"handle":handle,"options":options["publicKey"]}),
    ))
}

pub(super) async fn save<S: Storage>(store: &S, db: &S::Db, state: Value) -> AuthResult<String> {
    let mut seed = [0; 32];
    getrandom::fill(&mut seed).map_err(unavailable)?;
    let handle = URL_SAFE_NO_PAD.encode(seed);
    let now = now_millis();
    store.write(db, Op::Prune(now)).await?;
    let data = json!({"handle":digest(&handle),"state":state}).to_string();
    if store
        .write(db, Op::Start(&id(), &data, now + 120_000, now))
        .await?
        != 1
    {
        return Err(unavailable(()));
    }
    Ok(handle)
}

pub(super) async fn take<S: Storage>(store: &S, db: &S::Db, handle: &str) -> AuthResult<Value> {
    if handle.len() != 43 {
        return Err(denied());
    }
    let data = store
        .read(
            db,
            Op::Take(&digest(handle), now_millis()),
            store::first_text,
        )
        .await?
        .into_iter()
        .next()
        .ok_or_else(denied)?;
    let value: Value = serde_json::from_str(&data).map_err(unavailable)?;
    Ok(value["state"].clone())
}
