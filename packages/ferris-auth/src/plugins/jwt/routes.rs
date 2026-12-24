use super::{Jwt, lifecycle::now};
use axum::{
    Json, Router,
    http::{HeaderMap, StatusCode},
    routing::get,
};
use serde_json::{Value, json};
use std::future::Future;

/// Trusted projection of the current user. Do not include session secrets.
pub struct SessionClaims {
    pub subject: String,
    pub payload: Value,
}

fn digest(h: &HeaderMap, browser: &str) -> Option<String> {
    let mut origins = h.get_all("origin").iter();
    if origins.next()? != browser || origins.next().is_some() {
        return None;
    }
    let mut cookies = h.get_all("cookie").iter();
    let count = cookies
        .next()?
        .to_str()
        .ok()?
        .split(';')
        .filter(|s| s.trim().starts_with("__Host-better-auth.session_token="))
        .count();
    if count != 1 || cookies.next().is_some() {
        return None;
    }
    crate::auth::cookie::session_digest(h)
}

impl Jwt {
    pub fn get_token(&self, user: SessionClaims) -> Option<String> {
        let mut c = user.payload;
        let map = c.as_object_mut()?;
        if user.subject.is_empty()
            || ["iss", "aud", "iat", "exp", "nbf"]
                .iter()
                .any(|k| map.contains_key(*k))
        {
            return None;
        }
        c["sub"] = json!(user.subject);
        c["iat"] = json!(now());
        self.sign_jwt(c)
    }

    /// Public keys only. Mount under the application's auth prefix.
    pub fn router(&self) -> Router {
        let jwt = self.clone();
        Router::new().route(
            "/jwks",
            get(move || async move {
                jwt.get_jwks()
                    .map(Json)
                    .ok_or(StatusCode::SERVICE_UNAVAILABLE)
            }),
        )
    }

    /// Explicit opt-in. Resolve the session digest against live server state on every GET.
    pub fn session_router<F, Fut>(&self, browser: &str, resolve: F) -> Option<Router>
    where
        F: Fn(String) -> Fut + Send + Sync + Clone + 'static,
        Fut: Future<Output = Option<SessionClaims>> + Send + 'static,
    {
        if auth_oauth_provider::secure(&format!("{browser}/"))?
            .origin()
            .ascii_serialization()
            != browser
        {
            return None;
        }
        let jwt = self.clone();
        let browser = browser.to_owned();
        Some(self.router().route(
            "/token",
            get(move |h: HeaderMap| async move {
                let deny = || {
                    (
                        StatusCode::UNAUTHORIZED,
                        Json(json!({"code":"UNAUTHORIZED","message":"Unauthorized"})),
                    )
                };
                let key = digest(&h, &browser).ok_or_else(deny)?;
                let user = resolve(key).await.ok_or_else(deny)?;
                let token = jwt.get_token(user).ok_or_else(deny)?;
                Ok::<_, (StatusCode, Json<Value>)>((
                    [("cache-control", "no-store")],
                    Json(json!({"token":token})),
                ))
            }),
        ))
    }
}
