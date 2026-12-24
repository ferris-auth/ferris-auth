use super::*;
use crate::auth::session::lookup_on;

pub(in crate::auth::identity) fn routes() -> Router<Arc<Auth>> {
    Router::new()
        .route("/two-factor/enable", post(enable))
        .route("/two-factor/get-totp-uri", post(manage))
        .route("/two-factor/generate-backup-codes", post(manage))
        .route("/two-factor/verify-totp", post(check))
        .route("/two-factor/verify-backup-code", post(check))
}

#[derive(Deserialize)]
struct Enable {
    password: String,
    issuer: Option<String>,
    method: Option<String>,
}

async fn enable(
    State(a): State<Arc<Auth>>,
    h: HeaderMap,
    Json(i): Json<Enable>,
) -> AuthResult<Json<Value>> {
    if !matches!(i.method.as_deref(), None | Some("totp")) {
        return Err(bad());
    }
    if let Some(label) = &i.issuer {
        auth_core::Registry::default()
            .register(crate::plugins::two_factor_with_issuer(label))
            .map_err(|_| bad())?;
    }
    let issuer = i
        .issuer
        .as_deref()
        .or(a.plugins.totp_issuer())
        .unwrap_or("Better Auth");
    enroll::start(&a, &h, i.password, Some(issuer), false).await
}

async fn manage(
    State(a): State<Arc<Auth>>,
    h: HeaderMap,
    uri: axum::http::Uri,
    Json(i): Json<Setup>,
) -> AuthResult<Json<Value>> {
    let s = recheck(&a, &h, i.password).await?;
    let db = a.database.connect().map_err(unavailable)?;
    let tx = db
        .transaction_with_behavior(libsql::TransactionBehavior::Immediate)
        .await
        .map_err(unavailable)?;
    let result = async {
        let fresh = lookup_on(&tx, &h, &a).await?.ok_or_else(denied)?;
        if fresh.session.id != s.session.id || fresh.user.id != s.user.id {
            return Err(denied());
        }
        let u = &fresh.user;
        let pending = (!u.two_factor_enabled).then_some(fresh.session.id.as_str());
        let (seed, _, _) = load::load(&a, &tx, &u.id, now_millis(), pending).await?;
        if uri.path().ends_with("/get-totp-uri") {
            let issuer = a.plugins.totp_issuer().unwrap_or("Better Auth");
            return Ok(Json(
                json!({"totpURI":format!("{}&digits=6&period=30",enroll::uri(&seed,issuer,&u.email)?)}),
            ));
        }
        if pending.is_some() {
            return Err(bad());
        }
        let (codes, hashes) = enroll::recovery();
        let op = Op::Rotate(&hashes, &u.id);
        if a.adapter
            .execute(&tx, Operation::Factors(op))
            .await
            .map_err(unavailable)?
            != 1
        {
            return Err(denied());
        }
        Ok(Json(json!({"status":true,"backupCodes":codes})))
    }
    .await;
    if result.is_ok() {
        tx.commit().await
    } else {
        tx.rollback().await
    }
    .map_err(unavailable)?;
    result
}

async fn check(
    State(a): State<Arc<Auth>>,
    h: HeaderMap,
    uri: axum::http::Uri,
    Json(i): Json<Confirm>,
) -> AuthResult<Json<Value>> {
    let s = current(&a, &h).await?;
    let backup = uri.path().ends_with("/verify-backup-code");
    let valid = if backup {
        s.user.two_factor_enabled && i.code.len() == 43
    } else {
        i.code.len() == 6 && i.code.bytes().all(|c| c.is_ascii_digit())
    };
    if !valid {
        return Err(denied());
    }
    let db = a.database.connect().map_err(unavailable)?;
    let pending = (!s.user.two_factor_enabled).then_some(s.session.id.as_str());
    verify::consume(&a, &db, &s.user.id, &i.code, pending, Some(&h)).await?;
    let fresh = current(&a, &h).await?;
    Ok(Json(json!({"user":fresh.user})))
}
