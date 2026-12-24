use super::*;
use crate::adapters::{Adapter, Operation};
use auth_core::storage::passkeys::{Op, Registration};
use webauthn_rs::prelude::*;
mod ceremony;
mod finish;
mod store;
pub(super) mod manage;
mod metadata;
pub(super) fn routes() -> Router<Arc<Auth>> {
    Router::new()
        .route("/passkey/register", post(register))
        .route("/passkey/login", post(login))
        .route("/passkey/finish", post(finish::complete))
        .route("/passkey", get(store::list))
        .route("/passkey/revoke", post(store::revoke))
}

#[derive(Deserialize)]
struct Register {
    password: String,
}
#[derive(Deserialize)]
struct Login {
    username: String,
    turnstile: Option<String>,
}

async fn register(
    State(auth): State<Arc<Auth>>,
    h: HeaderMap,
    Json(input): Json<Register>,
) -> AuthResult<Json<Value>> {
    let s = recheck(&auth, &h, input.password).await?;
    let db = auth.database.connect().map_err(unavailable)?;
    let keys = store::load(auth.adapter, &db, &s.user.id).await?;
    if keys.len() >= 10 {
        return Err(bad());
    }
    let ids = keys.iter().map(|k| k.cred_id().clone()).collect();
    let (options, state) = auth
        .identity
        .advanced()?
        .web
        .start_passkey_registration(
            Uuid::parse_str(&s.user.id).map_err(unavailable)?,
            &s.user.username,
            &s.user.name,
            Some(ids),
        )
        .map_err(|_| bad())?;
    ceremony::start(
        auth.adapter,
        &db,
        json!(options),
        json!({"register":state,"user":s.user.id,"session":s.session.id}),
    )
    .await
}

async fn login(State(auth): State<Arc<Auth>>, Json(input): Json<Login>) -> AuthResult<Json<Value>> {
    let _attempt = super::super::sign_in::admit(&auth)?;
    auth.identity.challenge(input.turnstile).await?;
    let db = auth.database.connect().map_err(unavailable)?;
    let name = super::super::credentials::normalize_username(&input.username).ok_or_else(denied)?;
    let user: String = auth
        .adapter
        .query(&db, Operation::Passkeys(Op::User(&name, now_millis())))
        .await
        .map_err(unavailable)?
        .next()
        .await
        .map_err(unavailable)?
        .ok_or_else(denied)?
        .get(0)
        .map_err(unavailable)?;
    let keys = store::load(auth.adapter, &db, &user).await?;
    if keys.is_empty() {
        return Err(denied());
    }
    let (options, state) = auth
        .identity
        .advanced()?
        .web
        .start_passkey_authentication(&keys)
        .map_err(|_| denied())?;
    ceremony::start(
        auth.adapter,
        &db,
        json!(options),
        json!({"login":state,"user":user}),
    )
    .await
}
