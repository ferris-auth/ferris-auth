use super::*;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};

pub(super) fn encoded(key: &Passkey) -> String {
    URL_SAFE_NO_PAD.encode(key.cred_id())
}
pub(super) fn first_text(row: &dyn Row) -> AuthResult<String> {
    row.text(0)?.ok_or_else(|| unavailable(()))
}
pub(super) async fn load<S: Storage>(
    store: &S,
    db: &S::Db,
    user: &str,
) -> AuthResult<Vec<Passkey>> {
    store
        .read(db, Op::Load(user), |row| {
            serde_json::from_str(&first_text(row)?).map_err(unavailable)
        })
        .await
}
pub(super) async fn add<S: Storage>(
    store: &S,
    db: &S::Db,
    s: &Principal,
    key: &Passkey,
    details: Option<auth_core::storage::passkeys::Details<'_>>,
) -> AuthResult<String> {
    let value = json!(key);
    let cred = &value["cred"];
    let count = cred["counter"].as_i64().ok_or_else(bad)?;
    let backed = cred["backup_state"].as_bool().ok_or_else(bad)?;
    let kind = if cred["backup_eligible"] == true {
        "multiDevice"
    } else {
        "singleDevice"
    };
    let id = id();
    let registration = Registration {
        id: &id,
        user: &s.id,
        key: &value.to_string(),
        credential: &encoded(key),
        counter: count,
        device: kind,
        backed,
        now: now_millis(),
        session: &s.session,
    };
    let op = match details {
        None => Op::Add(registration),
        Some(d) => Op::Enroll(registration, d),
    };
    let n = store.write(db, op).await.map_err(|_| bad())?;
    if n != 1 {
        return Err(denied());
    }
    Ok(id)
}

pub(super) async fn list<H: Host>(
    State(auth): State<Arc<H>>,
    h: HeaderMap,
) -> AuthResult<Json<Value>> {
    let db = auth.connect()?;
    let s = auth.current(&db, &h).await?;
    let keys = auth
        .read(&db, Op::List(&s.id), |row| {
            Ok(json!({"id":first_text(row)?,"createdAt":row.number(1)?}))
        })
        .await?;
    Ok(Json(json!(keys)))
}
#[derive(Deserialize)]
pub(super) struct Revoke {
    id: Uuid,
    password: String,
}
pub(super) async fn revoke<H: Host>(
    State(auth): State<Arc<H>>,
    h: HeaderMap,
    Json(input): Json<Revoke>,
) -> AuthResult<Code> {
    let (tx, s) = auth.begin_verified(&h, input.password).await?;
    let result = auth.write(&tx, Op::Revoke(&s.id, &input.id.to_string())).await;
    auth.end(tx, matches!(result, Ok(1))).await?;
    match result? {
        1 => Ok(Code::NO_CONTENT),
        _ => Err(bad()),
    }
}
