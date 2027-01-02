use super::*;
use axum::response::Result;
use input::{authorize, reject, string};

pub(in crate::auth::identity) fn routes() -> Router<Arc<Auth>> {
    Router::new()
        .route("/two-factor/enable", post(enable))
        .route("/two-factor/disable", post(disable::disable))
        .route("/two-factor/send-otp", post(otp::send))
        .route("/two-factor/verify-otp", post(otp::verify))
        .route("/two-factor/get-totp-uri", post(manage))
        .route("/two-factor/generate-backup-codes", post(manage))
        .route("/two-factor/verify-totp", post(proof::check))
        .route("/two-factor/verify-backup-code", post(proof::check))
}

async fn enable(
    State(a): State<Arc<Auth>>,
    h: HeaderMap,
    opts: Option<Extension<TwoFactorOptions>>,
    Json(i): Json<Value>,
) -> Result<Json<Value>> {
    let password = string(&i, "password")?;
    let method = match i.get("method").map(Value::as_str) {
        None | Some(Some("totp")) => "totp",
        Some(Some("otp")) => "otp",
        _ => {
            return Err(reject(
                "VALIDATION_ERROR",
                r#"[body.method] Invalid option: expected one of "otp"|"totp""#,
            ));
        }
    };
    let custom = i.get("issuer").map(|_| string(&i, "issuer")).transpose()?;
    let authorized = authorize(&a, &h, password).await?;
    // Delivery is an extra proof method, never an enrollment shortcut.
    if method == "otp" {
        return Err(reject("OTP_NOT_CONFIGURED", "OTP is not available"));
    }
    if authorized.1.user.two_factor_enabled {
        return Err(reject("TOTP_ALREADY_ENABLED", "TOTP is already enabled"));
    }
    if let Some(label) = custom {
        auth_core::Registry::default()
            .register(crate::plugins::two_factor_with_issuer(label))
            .map_err(|_| bad())?;
    }
    let issuer = custom.or(a.plugins.totp_issuer()).unwrap_or("Better Auth");
    let recoverable = opts.is_some_and(|o| o.recoverable);
    Ok(enroll::start(&a, authorized, Some(issuer), false, recoverable).await?)
}

pub(super) async fn manage(
    State(a): State<Arc<Auth>>,
    h: HeaderMap,
    uri: axum::http::Uri,
    opts: Option<Extension<TwoFactorOptions>>,
    Json(i): Json<Value>,
) -> Result<Json<Value>> {
    let (tx, fresh) = authorize(&a, &h, string(&i, "password")?).await?;
    let u = &fresh.user;
    let pending = (!u.two_factor_enabled).then_some(fresh.session.id.as_str());
    let read = uri.path().ends_with("/get-totp-uri");
    if !read && pending.is_some() {
        return Err(reject("TWO_FACTOR_NOT_ENABLED", "Two factor isn't enabled"));
    }
    let seed = match load::load(&a, &tx, &u.id, now_millis(), pending).await {
        Err((Code::UNAUTHORIZED, _)) if pending.is_some() => return Err(input::no_totp()),
        result => result?.0,
    };
    let data = if read {
        let issuer = a.plugins.totp_issuer().unwrap_or("Better Auth");
        let label = enroll::uri(&seed, issuer, &u.email)?;
        json!({"totpURI":format!("{label}&digits=6&period=30")})
    } else {
        let (codes, stored) = recovery::issue(&a, &u.id, opts.is_some_and(|o| o.recoverable))?;
        verify::once(&a, &tx, Op::Rotate(&stored, &u.id)).await?;
        json!({"status":true,"backupCodes":codes})
    };
    tx.commit().await.map_err(unavailable)?;
    Ok(Json(data))
}
