use super::*;
use crate::adapters::Operation;
use auth_core::storage::factors::Op;
mod enroll;
mod load;
mod manage;
mod verify;
use super::super::cookie::{digest, random_token};
pub(super) use manage::routes as standalone;
pub(super) fn routes() -> Router<Arc<Auth>> {
    Router::new()
        .route("/two-factor/setup", post(setup))
        .route("/two-factor/confirm", post(confirm))
}
#[derive(Deserialize)]
struct Setup {
    password: String,
}
#[derive(Deserialize)]
struct Confirm {
    code: String,
}
async fn setup(
    State(auth): State<Arc<Auth>>,
    h: HeaderMap,
    Json(input): Json<Setup>,
) -> AuthResult<Json<Value>> {
    enroll::start(&auth, &h, input.password, auth.plugins.totp_issuer(), true).await
}

async fn confirm(
    State(auth): State<Arc<Auth>>,
    h: HeaderMap,
    Json(input): Json<Confirm>,
) -> AuthResult<Code> {
    let s = current(&auth, &h).await?;
    let db = auth.database.connect().map_err(unavailable)?;
    verify::consume(&auth, &db, &s.user.id, &input.code, Some(&s.session.id), Some(&h)).await?;
    Ok(Code::NO_CONTENT)
}

pub(in crate::auth) async fn factor(
    auth: &Auth,
    db: &Connection,
    user: &User,
    code: Option<String>,
) -> AuthResult<()> {
    if user.two_factor_enabled {
        verify::consume(auth, db, &user.id, &code.ok_or_else(denied)?, None, None).await?;
    }
    Ok(())
}
