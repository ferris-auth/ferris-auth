use super::*;
use crate::auth::{read_user, session::create_session};
use axum::response::{IntoResponse, Response};

#[derive(Deserialize)]
pub(super) struct Finish {
    handle: String,
    credential: Value,
    code: Option<String>,
}
pub(super) async fn complete(
    State(auth): State<Arc<Auth>>,
    h: HeaderMap,
    Json(input): Json<Finish>,
) -> AuthResult<Response> {
    let db = auth.database.connect().map_err(unavailable)?;
    let state = ceremony::take(&db, &input.handle).await?;
    let user = state["user"].as_str().ok_or_else(denied)?;
    let web = &auth.identity.advanced()?.web;
    if !state["register"].is_null() {
        let s = current(&auth, &h).await?;
        if state["session"] != s.session.id || user != s.user.id {
            return Err(denied());
        }
        let reg = serde_json::from_value(input.credential).map_err(|_| bad())?;
        let challenge = serde_json::from_value(state["register"].clone()).map_err(unavailable)?;
        let key = web
            .finish_passkey_registration(&reg, &challenge)
            .map_err(|_| denied())?;
        store::add(&db, &s, &key).await?;
        return Ok(Code::NO_CONTENT.into_response());
    }
    let assertion = serde_json::from_value(input.credential).map_err(|_| bad())?;
    let challenge = serde_json::from_value(state["login"].clone()).map_err(unavailable)?;
    let result = web
        .finish_passkey_authentication(&assertion, &challenge)
        .map_err(|_| denied())?;
    if !result.user_verified() {
        return Err(denied());
    }
    let mut key = store::load(&db, user)
        .await?
        .into_iter()
        .find(|k| k.cred_id() == result.cred_id())
        .ok_or_else(denied)?;
    key.update_credential(&result).ok_or_else(denied)?;
    let row = db
        .query(
            &crate::auth::managed::sql("SELECT id,name,email,emailVerified,role,username,twoFactorEnabled,
        coalesce(displayUsername,username),createdAt,updatedAt,image,banned,banReason,banExpires FROM auth_user WHERE id=? AND EXISTS(SELECT 1 FROM human_member WHERE userId=auth_user.id) AND (banned=0 OR banExpires<=?)",auth.managed),
            params![user, now_millis()],
        )
        .await
        .map_err(unavailable)?
        .next()
        .await
        .map_err(unavailable)?
        .ok_or_else(denied)?;
    let record = read_user(&row, 0).map_err(unavailable)?;
    drop(row);
    factor(&auth, &db, &record, input.code).await?;
    let count = result.counter() as i64;
    let n = db
        .execute(
            "UPDATE passkey SET publicKey=?1,counter=?2,backedUp=?3
        WHERE userId=?4 AND credentialID=?5 AND (counter<?2 OR (counter=0 AND ?2=0))",
            params![
                json!(key).to_string(),
                count,
                result.backup_state() as i64,
                user,
                store::encoded(&key)
            ],
        )
        .await
        .map_err(unavailable)?;
    if n != 1 {
        return Err(denied());
    }
    create_session(&db, &h, record, auth.managed).await
}
