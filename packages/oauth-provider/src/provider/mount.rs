use super::*;
impl Service {
    pub fn attach(self, db: Arc<Database>, browser: &str) -> io::Result<Arc<Server>> {
        let config = self;
        let base = secure(&format!("{browser}/")).ok_or_else(fail)?;
        if base.origin().ascii_serialization() != browser
            || ((config.self_service || config.resources.is_some() || config.clients.is_some())
                && config.client.is_none())
            || (!config.grants.is_empty() && config.private.is_none())
            || (config.private.is_some() && config.client.is_none())
            || (config.dynamic && config.clients.is_none())
            || (config.admin_default_resource
                && (config.clients.is_none() || config.resources.is_none()))
            || (config.query_key.is_some() && config.client.is_none())
            || (config.continuation_page.is_some() && config.query_key.is_none())
            || (config.authorization_login_page.is_some() && browser != config.origin)
        {
            return Err(fail());
        }
        Ok(Arc::new(Server {
            config,
            db,
            browser: browser.into(),
        }))
    }
}
impl Server {
    pub fn router(self: &Arc<Self>) -> Router {
        let state = self.clone();
        let mut r = Router::new();
        if state.registered().is_some() {
            r = r
                .route(
                    "/.well-known/oauth-authorization-server",
                    get(discovery::issuer),
                )
                .route(
                    "/.well-known/oauth-authorization-server/api/auth",
                    get(discovery::issuer),
                )
                .route(
                    "/api/auth/.well-known/oauth-authorization-server",
                    get(discovery::issuer),
                )
                .route("/api/auth/oauth2/authorize", get(authorize::get_start))
                .route("/api/auth/oauth2/consent", post(approve::consent))
                .route("/api/auth/oauth2/token", post(exchange::token))
                .route("/api/auth/oauth2/revoke", post(access::revoke));
            r = optional::optional(&state, r);
        }
        r.with_state(state)
            .layer(DefaultBodyLimit::max(8192))
            .layer(axum::middleware::map_response(
                |r| async move { no_store(r) },
            ))
    }
}
