use super::*;

use axum::response::{IntoResponse, Response};

#[derive(Deserialize)]
pub(super) struct Finish {
    handle: String,
    credential: Value,
    code: Option<String>,
}
pub(super) async fn complete<H: Host>(
    State(auth): State<Arc<H>>,
    h: HeaderMap,
    Json(input): Json<Finish>,
) -> AuthResult<Response> {
    let db = auth.connect()?;
    let state = ceremony::take(auth.as_ref(), &db, &input.handle).await?;
    let user = state["user"].as_str().ok_or_else(denied)?;
    let web = auth.web()?;
    if !state["register"].is_null() {
        let s = auth.current(&db, &h).await?;
        if state["session"] != s.session || user != s.id {
            return Err(denied());
        }
        let reg = serde_json::from_value(input.credential).map_err(|_| bad())?;
        let challenge = serde_json::from_value(state["register"].clone()).map_err(unavailable)?;
        let key = web
            .finish_passkey_registration(&reg, &challenge)
            .map_err(|_| denied())?;
        store::add(auth.as_ref(), &db, &s, &key, None).await?;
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
    let key = store::load(auth.as_ref(), &db, user)
        .await?
        .into_iter()
        .find(|k| k.cred_id() == result.cred_id())
        .ok_or_else(denied)?;
    let record = auth.factor(&db, user, input.code).await?;
    advance(auth.as_ref(), &db, user, key, result).await?;
    auth.issue(&db, &h, record).await
}

pub(super) async fn advance<H: Host>(
    auth: &H,
    db: &H::Db,
    user: &str,
    mut key: Passkey,
    result: AuthenticationResult,
) -> AuthResult<()> {
    key.update_credential(&result).ok_or_else(denied)?;
    let n = auth
        .write(
            db,
            Op::Advance {
                key: &json!(key).to_string(),
                counter: i64::from(result.counter()),
                backed: result.backup_state(),
                user,
                credential: &store::encoded(&key),
            },
        )
        .await?;
    if n != 1 {
        return Err(denied());
    }
    Ok(())
}
