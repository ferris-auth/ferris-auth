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
        keys(
            &self.options.jwks_path,
            move || async move { jwt.get_jwks() },
        )
    }

    /// Explicit opt-in. Resolve the session digest against live server state on every GET.
    pub fn session_router<F, Fut>(&self, browser: &str, resolve: F) -> Option<Router>
    where
        F: Fn(String) -> Fut + Send + Sync + Clone + 'static,
        Fut: Future<Output = Option<SessionClaims>> + Send + 'static,
    {
        let jwt = self.clone();
        sessions(self.router(), browser, resolve, move |user| async move {
            jwt.get_token(user)
        })
    }
}

pub(super) fn keys<F, Fut>(path: &str, load: F) -> Router
where
    F: FnOnce() -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = Option<Value>> + Send + 'static,
{
    Router::new().route(
        path,
        get(move || async move {
            load()
                .await
                .map(Json)
                .ok_or(StatusCode::SERVICE_UNAVAILABLE)
        }),
    )
}

pub(super) fn sessions<F, Fut, G, Out>(
    router: Router,
    browser: &str,
    resolve: F,
    sign: G,
) -> Option<Router>
where
    F: Fn(String) -> Fut + Send + Sync + Clone + 'static,
    Fut: Future<Output = Option<SessionClaims>> + Send + 'static,
    G: FnOnce(SessionClaims) -> Out + Send + Sync + Clone + 'static,
    Out: Future<Output = Option<String>> + Send + 'static,
{
    if auth_oauth_provider::secure(&format!("{browser}/"))?
        .origin()
        .ascii_serialization()
        != browser
    {
        return None;
    }

    let browser = browser.to_owned();
    Some(router.route(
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
            let token = sign(user)
                .await
                .ok_or(StatusCode::SERVICE_UNAVAILABLE)
                .map_err(|s| (s, Json(json!({"code":"UNAVAILABLE"}))))?;
            Ok::<_, (StatusCode, Json<Value>)>((
                [("cache-control", "no-store")],
                Json(json!({"token":token})),
            ))
        }),
    ))
}
