use super::*;
use crate::Builder;
impl Builder {
    pub fn provider(mut self, settings: Service) -> io::Result<Self> {
        if self.2.replace(settings).is_some() {
            return Err(fail());
        }
        Ok(self)
    }
    /// Absolute paths, for a host mounting its interactive router separately.
    pub fn managed_provider(self, db: Arc<libsql::Database>, browser: &str) -> io::Result<Router> {
        if self.2.is_none() {
            return Err(fail());
        }
        self.protocol(crate::storage::local(db), browser)
    }
    pub(crate) fn protocol(&self, db: Arc<Database>, browser: &str) -> io::Result<Router> {
        let p = self.plugins();
        let Some(config) = self.2.clone() else {
            return if p.has("jwt") {
                Err(fail())
            } else {
                Ok(Router::new())
            };
        };
        let base = secure(&format!("{browser}/")).ok_or_else(fail)?;
        if base.origin().ascii_serialization() != browser
            || !p.has("jwt")
            || !crate::auth::schema::plan::strict(p)
            || self.adapter_name() != "sea-orm"
            || ((config.self_service || config.resources.is_some() || config.clients.is_some())
                && config.client.is_none())
            || (config.dynamic && config.clients.is_none())
            || (config.query_key.is_some() && config.client.is_none())
            || config.client.is_some() != p.has("oauth-provider")
            || (config.tool.is_some() || config.handler.is_some()) != p.mcp()
        {
            return Err(fail());
        }
        let state = Arc::new(Server {
            config,
            db,
            browser: browser.into(),
        });
        let mut r = Router::new()
            .route("/api/auth/jwks", get(discovery::jwks))
            .route("/api/auth/token", get(session::token))
            .route("/api/auth/verify", post(session::verify));
        if let Some(c) = &state.config.client {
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
                .route("/api/auth/oauth2/authorize", get(authorize::start))
                .route("/api/auth/oauth2/consent", post(approve::consent))
                .route("/api/auth/oauth2/token", post(exchange::token))
                .route("/api/auth/oauth2/revoke", post(access::revoke));
            if state.query_key.is_some() {
                r = self_service::continuation(r);
            }
            if state.clients.is_some() {
                r = clients::routes(r);
            }
            if state.self_service {
                r = self_service::routes(r);
            }
            if p.mcp() {
                if c.resource != format!("{}/mcp", state.origin) || c.scope != "mcp:read" {
                    return Err(fail());
                }
                r = r
                    .route(
                        "/.well-known/oauth-protected-resource",
                        get(discovery::resource),
                    )
                    .route(
                        "/.well-known/oauth-protected-resource/mcp",
                        get(discovery::resource),
                    )
                    .route("/mcp", post(resource::handle));
            }
        }
        Ok(r.with_state(state)
            .layer(DefaultBodyLimit::max(8192))
            .layer(axum::middleware::map_response(
                |r| async move { no_store(r) },
            )))
    }
}
