use super::*;
use axum::response::{IntoResponse, Response};

pub(in crate::auth::identity) fn routes() -> Router<Arc<Auth>> {
    Router::new()
        .route("/two-factor/enable", post(enable))
        .route("/two-factor/disable", post(disable::disable))
        .route("/two-factor/send-otp", post(otp::send))
        .route("/two-factor/verify-otp", post(otp::verify))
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
    opts: Option<Extension<TwoFactorOptions>>,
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
    enroll::start(
        &a,
        &h,
        i.password,
        Some(issuer),
        false,
        opts.is_some_and(|o| o.recoverable),
    )
    .await
}

async fn manage(
    State(a): State<Arc<Auth>>,
    h: HeaderMap,
    uri: axum::http::Uri,
    opts: Option<Extension<TwoFactorOptions>>,
    Json(i): Json<Setup>,
) -> AuthResult<Json<Value>> {
    let (tx, fresh) = access::setup(&a, &h, i.password).await?;
    let result = async {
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
        let (codes, stored) = recovery::issue(&a, &u.id, opts.is_some_and(|o| o.recoverable))?;
        verify::once(&a, &tx, Op::Rotate(&stored, &u.id)).await?;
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
    opts: Option<Extension<TwoFactorOptions>>,
    Json(i): Json<Confirm>,
) -> AuthResult<Response> {
    let backup = uri.path().ends_with("/verify-backup-code");
    let Some(s) = session_for_headers(&a, &h).await? else {
        let Some(Extension(cfg)) = opts else {
            return Err(denied());
        };
        return flow::check(&a, &h, &cfg, i, backup).await;
    };
    let valid = if backup {
        s.user.two_factor_enabled && matches!(i.code.len(), 11 | 43)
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
    Ok(Json(json!({"user":fresh.user})).into_response())
}
