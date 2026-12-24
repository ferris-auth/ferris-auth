use super::*;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};

pub(super) fn encoded(key: &Passkey) -> String {
    URL_SAFE_NO_PAD.encode(key.cred_id())
}

pub(super) async fn load(
    adapter: Adapter,
    db: &Connection,
    user: &str,
) -> AuthResult<Vec<Passkey>> {
    let mut rows = adapter
        .query(db, Operation::Passkeys(Op::Load(user)))
        .await
        .map_err(unavailable)?;
    let mut result = vec![];
    while let Some(row) = rows.next().await.map_err(unavailable)? {
        let data: String = row.get(0).map_err(unavailable)?;
        result.push(serde_json::from_str(&data).map_err(unavailable)?);
    }
    Ok(result)
}

pub(super) async fn add(
    adapter: Adapter,
    db: &Connection,
    s: &SessionResponse,
    key: &Passkey,
) -> AuthResult<()> {
    let value = json!(key);
    let cred = &value["cred"];
    let count = cred["counter"].as_i64().ok_or_else(bad)?;
    let backed = cred["backup_state"].as_bool().ok_or_else(bad)?;
    let kind = if cred["backup_eligible"] == true {
        "multiDevice"
    } else {
        "singleDevice"
    };
    let n = adapter
        .execute(
            db,
            Operation::Passkeys(Op::Add(Registration {
                id: &id(),
                user: &s.user.id,
                key: &value.to_string(),
                credential: &encoded(key),
                counter: count,
                device: kind,
                backed,
                now: now_millis(),
                session: &s.session.id,
            })),
        )
        .await
        .map_err(|_| bad())?;
    if n != 1 {
        return Err(denied());
    }
    Ok(())
}

pub(super) async fn list(State(auth): State<Arc<Auth>>, h: HeaderMap) -> AuthResult<Json<Value>> {
    let s = current(&auth, &h).await?;
    let db = auth.database.connect().map_err(unavailable)?;
    let mut rows = auth
        .adapter
        .query(&db, Operation::Passkeys(Op::List(&s.user.id)))
        .await
        .map_err(unavailable)?;
    let mut keys = vec![];
    while let Some(row) = rows.next().await.map_err(unavailable)? {
        keys.push(json!({"id":row.get::<String>(0).map_err(unavailable)?,
          "createdAt":row.get::<Option<i64>>(1).map_err(unavailable)?}));
    }
    Ok(Json(json!(keys)))
}
#[derive(Deserialize)]
pub(super) struct Revoke {
    id: Uuid,
    password: String,
}
pub(super) async fn revoke(
    State(auth): State<Arc<Auth>>,
    h: HeaderMap,
    Json(input): Json<Revoke>,
) -> AuthResult<Code> {
    let s = recheck(&auth, &h, input.password).await?;
    let db = auth.database.connect().map_err(unavailable)?;
    let n = auth
        .adapter
        .execute(
            &db,
            Operation::Passkeys(Op::Revoke(&s.user.id, &input.id.to_string())),
        )
        .await
        .map_err(unavailable)?;
    if n != 1 {
        return Err(bad());
    }
    Ok(Code::NO_CONTENT)
}
