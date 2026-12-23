use super::*;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};

pub(super) fn encoded(key: &Passkey) -> String {
    URL_SAFE_NO_PAD.encode(key.cred_id())
}

pub(super) async fn load(db: &Connection, user: &str) -> AuthResult<Vec<Passkey>> {
    let mut rows = db
        .query(
            "SELECT publicKey FROM passkey WHERE userId=? LIMIT 10",
            [user],
        )
        .await
        .map_err(unavailable)?;
    let mut result = vec![];
    while let Some(row) = rows.next().await.map_err(unavailable)? {
        let data: String = row.get(0).map_err(unavailable)?;
        result.push(serde_json::from_str(&data).map_err(unavailable)?);
    }
    Ok(result)
}

pub(super) async fn add(db: &Connection, s: &SessionResponse, key: &Passkey) -> AuthResult<()> {
    let value = json!(key);
    let cred = &value["cred"];
    let count = cred["counter"].as_i64().ok_or_else(bad)?;
    let backed = cred["backup_state"].as_bool().ok_or_else(bad)?;
    let kind = if cred["backup_eligible"] == true {
        "multiDevice"
    } else {
        "singleDevice"
    };
    let n=db.execute("INSERT INTO passkey(id,userId,publicKey,credentialID,counter,deviceType,backedUp,createdAt)
        SELECT ?1,?2,?3,?4,?5,?6,?7,?8 WHERE EXISTS(SELECT 1 FROM eligible_session WHERE allowedFrom<=?8 AND userId=?2 AND id=?9 AND expiresAt>?8)
        AND (SELECT count(*) FROM passkey WHERE userId=?2)<10",
        params![id(),s.user.id.as_str(),value.to_string(),encoded(key),count,kind,backed as i64,
          now_millis(),s.session.id.as_str()]).await.map_err(|_|bad())?;
    if n != 1 {
        return Err(denied());
    }
    Ok(())
}

pub(super) async fn list(State(auth): State<Arc<Auth>>, h: HeaderMap) -> AuthResult<Json<Value>> {
    let s = current(&auth, &h).await?;
    let db = auth.database.connect().map_err(unavailable)?;
    let mut rows = db
        .query(
            "SELECT id,createdAt FROM passkey WHERE userId=? ORDER BY createdAt",
            [s.user.id],
        )
        .await
        .map_err(unavailable)?;
    let mut keys = vec![];
    while let Some(row) = rows.next().await.map_err(unavailable)? {
        keys.push(json!({"id":row.get::<String>(0).map_err(unavailable)?,
          "createdAt":row.get::<i64>(1).map_err(unavailable)?}));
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
    let n = db
        .execute(
            "DELETE FROM passkey WHERE userId=? AND id=?",
            params![s.user.id, input.id.to_string()],
        )
        .await
        .map_err(unavailable)?;
    if n != 1 {
        return Err(bad());
    }
    Ok(Code::NO_CONTENT)
}
