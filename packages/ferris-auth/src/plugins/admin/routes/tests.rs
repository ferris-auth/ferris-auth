use super::*;
use crate::auth::{
    self, cookie,
    tests::{body, request},
};
use crate::storage::Source;
use axum::http::{HeaderValue, Method};
use libsql::Connection;
use libsql::params;
use uuid::Uuid;
mod access;
mod sessions;
mod policy;
mod listing;
mod management;
mod create;
mod support;
fn id() -> String {
    Uuid::now_v7().to_string()
}
const LIST: &str = "/admin/list-users";
const GET: &str = "/admin/get-user";
struct Fixture {
    _dir: tempfile::TempDir,
    db: Connection,
    app: Router,
    cookie: String,
}
impl Fixture {
    async fn init(enabled: bool) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let database = libsql::Builder::new_local(dir.path().join("admin.db"))
            .build()
            .await
            .unwrap();
        let mut profile = auth_core::Registry::default();
        use crate::plugins::*;
        for p in [username(), admin(), organization(true), two_factor()] {
            profile.register(p).unwrap()
        }
        auth::schema::install(&database, &profile, crate::adapters::selected())
            .await
            .unwrap();
        let db = database.connect().unwrap();
        let mut ids = vec![];
        for (name, role) in [
            ("alice", "user"),
            ("bob", "user"),
            ("chief", "superadmin"),
            ("manager", "admin"),
        ] {
            let user = id();
            db.execute(
                "INSERT INTO user (id,name,email,emailVerified,username,
              displayUsername,role,createdAt,updatedAt) VALUES(?1,?2,?3,1,?2,?2,?4,1,1)",
                params![user.as_str(), name, format!("{name}@example.invalid"), role],
            )
            .await
            .unwrap();
            ids.push(user);
        }
        auth::workspace::bootstrap(
            crate::adapters::selected(),
            &db.auth_connection(),
            &ids[2],
            1,
        )
        .await
        .unwrap();
        let token = cookie::random_token();
        db.execute(
            "INSERT INTO session(id,userId,token,activeOrganizationId,createdAt,updatedAt,
            expiresAt) SELECT ?,userId,?,organizationId,1,1,9999999999999 FROM member",
            params![id(), cookie::digest(&token)],
        )
        .await
        .unwrap();
        let mut reg = auth_core::Registry::default();
        if enabled {
            reg.register(crate::plugins::admin()).unwrap()
        }
        let state = Arc::new(Auth {
            managed: false,
            adapter: crate::adapters::selected(),
            plugins: reg.clone(),
            database: crate::storage::local(Arc::new(database)),
            identity: Default::default(),
            origin: HeaderValue::from_static("https://console.example.test"),
            attempts: Arc::new(tokio::sync::Mutex::new((std::time::Instant::now(), 0))),
        });
        let app = router(&reg).route("/get-session", get(session::get_session))
            .route("/sign-out", post(session::sign_out)).with_state(state);
        Self {
            db,
            app,
            cookie: format!("{}={token}", cookie::COOKIE),
            _dir: dir,
        }
    }
    async fn fetch(&self, path: &str, expected: u16) -> Value {
        let res = request(&self.app, Method::GET, path, &self.cookie, None).await;
        assert_eq!(res.status().as_u16(), expected);
        if expected == 200 {
            assert_eq!(res.headers()["cache-control"], "private, no-store")
        }
        if expected == 404 && path == LIST {
            return Value::Null;
        }
        body(res).await
    }
}

mod username;
