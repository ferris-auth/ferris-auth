use super::*;
use axum::response::{IntoResponse, Response, Result};
use verify::Verdict;

pub(super) struct Proof<'a> {
    pub code: &'a str,
    pub trust: bool,
    pub suppress: bool,
    backup: bool,
}

impl Proof<'_> {
    pub fn invalid(&self) -> Response {
        let (name, message) = if self.backup {
            ("INVALID_BACKUP_CODE", "Invalid backup code")
        } else {
            ("INVALID_CODE", "Invalid code")
        };
        crate::auth::errors::error(Code::UNAUTHORIZED, name, message)
    }
}

pub(super) async fn check(
    State(a): State<Arc<Auth>>,
    h: HeaderMap,
    uri: axum::http::Uri,
    opts: Option<Extension<TwoFactorOptions>>,
    Json(i): Json<Value>,
) -> Result<Response> {
    let backup = uri.path().ends_with("/verify-backup-code");
    let code = input::string(&i, "code")?;
    // Never let a backup code through the authenticator route or vice versa.
    let valid = if backup {
        matches!(code.len(), 11 | 43)
    } else {
        code.len() == 6 && code.bytes().all(|c| c.is_ascii_digit())
    };
    let proof = Proof {
        code: if valid { code } else { "" },
        suppress: backup && input::flag(&i, "disableSession")?,
        trust: input::flag(&i, "trustDevice")?,
        backup,
    };
    let Some(s) = session_for_headers(&a, &h).await? else {
        let Some(Extension(cfg)) = opts.filter(|o| o.login.is_some()) else {
            return Ok(otp::invalid_session());
        };
        return Ok(flow::check(&a, &h, &cfg, proof).await?);
    };
    if backup && !s.user.two_factor_enabled {
        return Err(input::reject(
            "BACKUP_CODES_NOT_ENABLED",
            "Backup codes aren't enabled",
        ));
    }
    if !valid && s.user.two_factor_enabled {
        return Ok(proof.invalid());
    }
    let db = a.database.connect().map_err(unavailable)?;
    let pending = (!s.user.two_factor_enabled).then_some(s.session.id.as_str());
    match verify::consume(&a, &db, &s.user.id, proof.code, pending, Some(&h)).await? {
        Verdict::MissingSetup => return Err(input::no_totp()),
        Verdict::Invalid => return Ok(proof.invalid()),
        Verdict::Accepted => {}
    }
    let fresh = current(&a, &h).await?;
    Ok(Json(json!({"user":fresh.user})).into_response())
}
