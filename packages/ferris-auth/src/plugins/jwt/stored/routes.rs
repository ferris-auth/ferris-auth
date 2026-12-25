use super::super::routes::{keys, sessions};
use super::*;
use axum::Router;
use std::future::Future;

impl StoredJwt {
    /// Supply a fresh connection to the same database on each call.
    pub fn router<D, F>(&self, connect: F) -> Router
    where
        D: Source + Send + 'static,
        F: Fn() -> Option<D> + Clone + Send + Sync + 'static,
    {
        let jwt = self.clone();
        keys(&self.options.jwks_path, move || async move {
            jwt.get_jwks(&connect()?).await
        })
    }

    /// Enable only with a trusted, live resolver of the browser session digest.
    pub fn session_router<D, C, F, Fut>(
        &self,
        connect: C,
        browser: &str,
        resolve: F,
    ) -> Option<Router>
    where
        D: Source + Send + 'static,
        C: Fn() -> Option<D> + Clone + Send + Sync + 'static,
        F: Fn(String) -> Fut + Send + Sync + Clone + 'static,
        Fut: Future<Output = Option<SessionClaims>> + Send + 'static,
    {
        let jwt = self.clone();
        sessions(
            self.router(connect.clone()),
            browser,
            resolve,
            move |user| async move { jwt.get_token(&connect()?, user).await },
        )
    }
}
