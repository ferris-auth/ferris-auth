//! Server-only calls sharing session checks, credentials and admission with the router.
use super::*;
use axum::http::HeaderMap;
use identity::denied;

/// Use headers from the authenticated request after applying host cookie mapping.
/// This handle is never a browser endpoint. The caller authorizes its own actions.
#[derive(Clone)]
pub struct ServerApi(pub(super) Arc<Auth>);

pub(super) async fn current(
    a: &Auth,
    tx: &crate::storage::Connection,
    h: &HeaderMap,
) -> AuthResult<SessionResponse> {
    if admin::routes::support::present(h) {
        return Err(denied());
    }
    session::lookup_on(tx, h, a).await?.ok_or_else(denied)
}

impl ServerApi {
    /// Verify the current user's password. Success is scoped to this call.
    /// No cookie, session, or reusable proof is issued.
    pub async fn verify_password(
        &self,
        headers: &HeaderMap,
        password: String,
    ) -> Result<(), (StatusCode, &'static str)> {
        identity::verify_password(&self.0, headers, password).await
    }

    /// Verify a fresh authenticator code on an already enrolled session.
    /// This never enrolls a factor, accepts a recovery code or starts a login.
    pub async fn verify_totp(
        &self,
        headers: &HeaderMap,
        code: &str,
    ) -> Result<(), (StatusCode, &'static str)> {
        identity::verify_totp(&self.0, headers, code).await
    }

    /// Relative routes for managed hosts opting into session self-service.
    pub fn session_routes(&self) -> Router {
        self.protect(devices::routes())
    }

    /// Relative backup-code generation and disable routes. Requires two-factor.
    pub fn recovery_routes(&self) -> io::Result<Router> {
        if !self.0.plugins.has("two-factor") {
            return Err(io::Error::other("Two-factor is disabled"));
        }
        Ok(self.protect(identity::recovery_routes()))
    }

    fn protect(&self, routes: Router<Arc<Auth>>) -> Router {
        routes
            .layer(DefaultBodyLimit::max(4096))
            .layer(middleware::from_fn_with_state(
                self.0.clone(),
                cors::browser_origin,
            ))
            .with_state(self.0.clone())
    }
}

pub(super) fn create(
    database: Arc<Database>,
    origin: HeaderValue,
    identity: identity::Settings,
    plugins: auth_core::Registry,
    managed: Option<managed::HostIdentity>,
    adapter: crate::adapters::Adapter,
) -> Arc<Auth> {
    Arc::new(Auth {
        managed,
        adapter,
        plugins,
        database,
        identity,
        origin,
        attempts: Arc::new(Mutex::new((Instant::now(), 0))),
    })
}

pub(crate) fn standalone(
    db: Arc<Database>,
    config: crate::Config,
    p: auth_core::Registry,
    adapter: crate::adapters::Adapter,
) -> io::Result<(Router, ServerApi)> {
    origin::validate(&config.origin)?;
    let h = HeaderValue::from_str(&config.origin).map_err(io::Error::other)?;
    let identity = identity::configure(config, &p)?;
    let a = create(db, h, identity, p, None, adapter);
    Ok((
        Router::new().nest("/api/auth", routes(a.clone())),
        ServerApi(a),
    ))
}
