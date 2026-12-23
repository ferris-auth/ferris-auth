use super::*;
mod verify;
use super::super::cookie::{digest, random_token};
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
    use chacha20poly1305::aead::{OsRng, rand_core::RngCore};
    let s = recheck(&auth, &h, input.password).await?;
    if s.user.two_factor_enabled {
        return Err(bad());
    }
    let mut raw = Zeroizing::new([0u8; 20]);
    OsRng.try_fill_bytes(&mut *raw).map_err(unavailable)?;
    let seed = totp_rs::Secret::from(*raw).to_base32();
    let mut enrollment = json!({"secret":seed});
    if let Some(issuer) = auth.plugins.totp_issuer() {
        let otp = totp_rs::Builder::new()
            .with_secret(totp_rs::Secret::from(*raw))
            .with_issuer(Some(issuer))
            .with_account_name(s.user.email.as_str())
            .build()
            .map_err(|_| bad())?;
        enrollment["totpURI"] = Value::String(otp.to_url().map_err(|_| bad())?);
    }
    let encrypted = auth
        .identity
        .advanced()?
        .keys
        .as_ref()
        .ok_or_else(denied)?
        .seal(Store::Totp, &s.user.id, &*raw)
        .map_err(unavailable)?;
    let codes: Vec<_> = (0..5).map(|_| random_token()).collect();
    let hashes: Vec<_> = codes.iter().map(|v| digest(v)).collect();
    let db = auth.database.connect().map_err(unavailable)?;
    let tx = db
        .transaction_with_behavior(libsql::TransactionBehavior::Immediate)
        .await
        .map_err(unavailable)?;
    let n = tx
        .execute(
            "INSERT INTO twoFactor(id,userId,secret,backupCodes)
        VALUES(?,?,?,?) ON CONFLICT(userId) DO UPDATE SET
        secret=excluded.secret,backupCodes=excluded.backupCodes WHERE verified=0",
            params![
                id(),
                s.user.id.as_str(),
                encrypted,
                json!(hashes).to_string()
            ],
        )
        .await
        .map_err(unavailable)?;
    if n != 1 {
        return Err(bad());
    }
    tx.execute(
        "INSERT INTO factor_state(userId,pendingSession,pendingUntil)
        VALUES(?,?,?) ON CONFLICT(userId) DO UPDATE SET
        pendingSession=excluded.pendingSession,pendingUntil=excluded.pendingUntil",
        params![s.user.id, s.session.id, now_millis() + 600000],
    )
    .await
    .map_err(unavailable)?;
    tx.commit().await.map_err(unavailable)?;
    enrollment["backupCodes"] = json!(codes);
    Ok(Json(enrollment))
}

async fn confirm(
    State(auth): State<Arc<Auth>>,
    h: HeaderMap,
    Json(input): Json<Confirm>,
) -> AuthResult<Code> {
    let s = current(&auth, &h).await?;
    let db = auth.database.connect().map_err(unavailable)?;
    verify::consume(&auth, &db, &s.user.id, &input.code, Some(&s.session.id)).await?;
    Ok(Code::NO_CONTENT)
}

pub(in crate::auth) async fn factor(
    auth: &Auth,
    db: &Connection,
    user: &User,
    code: Option<String>,
) -> AuthResult<()> {
    if user.two_factor_enabled {
        verify::consume(auth, db, &user.id, &code.ok_or_else(denied)?, None).await?;
    }
    Ok(())
}
