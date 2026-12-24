use super::*;
use axum::{Router, routing::post};

pub(in crate::auth) fn mount(mut r: Router<Arc<Auth>>, managed: bool) -> Router<Arc<Auth>> {
    if !managed {
        r = r.route("/is-username-available", post(availability::available))
            .route("/update-user", post(update::handle));
    }
    r.route("/sign-in/username", post(sign_in))
        .route("/change-password", post(crate::auth::password::change))
}

// Preserve access for already enrolled names accepted by the earlier bootstrap.
// A syntactically invalid unknown name still gets the upstream validation error.
pub(super) fn login_name(auth: &Auth, value: &str) -> Result<(String, Option<Response>), Response> {
    if let Some(normalize) = auth.managed.and_then(|policy| policy.normalize_username) {
        return normalize(value).map(|n| (n, None)).ok_or_else(|| {
            crate::auth::errors::error(
                StatusCode::UNAUTHORIZED,
                "INVALID_USERNAME_OR_PASSWORD",
                "Invalid username or password",
            )
        });
    }
    match input::validate(value) {
        Ok(name) => Ok((name, None)),
        Err(error) => match normalize_username(value) {
            Some(name) if value.trim() == value => Ok((name, Some(error))),
            _ => Err(error),
        },
    }
}
