use super::*;
use crate::adapters::Operation;
use crate::plugins::TwoFactorOptions;
use auth_core::storage::factors::Op;
use axum::Extension;
pub(super) mod access;
mod disable;
mod enroll;
mod flow;
mod input;
mod load;
mod manage;
mod otp;
mod proof;
mod recovery;
mod verify;
use super::super::cookie::{digest, random_token};
pub(super) use manage::routes as standalone;
fn random_chars(alphabet: &[u8], n: usize) -> AuthResult<String> {
    let mut value = String::with_capacity(n);
    let limit = 256 - 256 % alphabet.len();
    while value.len() < n {
        let mut bytes = Zeroizing::new([0; 16]);
        getrandom::fill(&mut *bytes).map_err(unavailable)?;
        for b in bytes.iter().map(|&c| c as usize).filter(|&b| b < limit) {
            value.push(alphabet[b % alphabet.len()] as char);
            if value.len() == n {
                break;
            }
        }
    }
    Ok(value)
}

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
    enroll::start(
        &auth,
        access::setup(&auth, &h, input.password).await?,
        auth.plugins.totp_issuer(),
        true,
        false,
    )
    .await
}

async fn confirm(
    State(auth): State<Arc<Auth>>,
    h: HeaderMap,
    Json(input): Json<Confirm>,
) -> AuthResult<Code> {
    let s = current(&auth, &h).await?;
    let db = auth.database.connect().map_err(unavailable)?;
    if !verify::consume(
        &auth,
        &db,
        &s.user.id,
        &input.code,
        Some(&s.session.id),
        Some(&h),
    )
    .await?
    .accepted()
    {
        return Err(denied());
    }
    Ok(Code::NO_CONTENT)
}

pub(in crate::auth) async fn factor(
    auth: &Auth,
    db: &Connection,
    user: &User,
    code: Option<String>,
) -> AuthResult<()> {
    if user.two_factor_enabled
        && !verify::consume(auth, db, &user.id, &code.ok_or_else(denied)?, None, None)
            .await?
            .accepted()
    {
        return Err(denied());
    }
    Ok(())
}

pub(in crate::auth) fn recovery_routes() -> Router<Arc<Auth>> {
    Router::new()
        .route("/two-factor/generate-backup-codes", post(manage::manage))
        .route("/two-factor/disable", post(disable::disable))
}

pub(in crate::auth) async fn verify_totp(a: &Auth, h: &HeaderMap, code: &str) -> AuthResult<()> {
    if !a.plugins.has("two-factor") || code.len() != 6 || !code.bytes().all(|b| b.is_ascii_digit()) {
        return Err(denied());
    }
    let tx = access::begin(a).await?;
    let s = crate::auth::server::current(a, &tx, h).await?;
    if !s.user.two_factor_enabled {
        return Err(denied());
    }
    let verdict = verify::check_on(a, &tx, &s.user.id, code, None).await?;
    tx.commit().await.map_err(unavailable)?;
    if verdict.accepted() { Ok(()) } else { Err(denied()) }
}
