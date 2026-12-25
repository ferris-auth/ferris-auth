use super::*;
use uuid::Uuid;

pub(super) struct Fixture {
    _dir: tempfile::TempDir,
    pub database: Arc<libsql::Database>,
    pub db: libsql::Connection,
    pub app: Router,
}

pub(super) async fn app(database: &Arc<libsql::Database>, plugin: auth_core::Plugin) -> Router {
    crate::Builder::default()
        .adapter(crate::adapters::selected())
        .plugin(plugin)
        .unwrap()
        .plugin(admin())
        .unwrap()
        .plugin(organization(false))
        .unwrap()
        .build(
            database.clone(),
            crate::Config {
                origin: ORIGIN.into(),
                factor_keyring: None,
                turnstile: None,
            },
        )
        .await
        .unwrap()
}

pub(super) fn managed(database: &Arc<libsql::Database>) -> Router {
    let mut plugins = auth_core::Registry::default();
    plugins.register(username_with_signup()).unwrap();
    crate::auth::build(
        crate::storage::local(database.clone()),
        axum::http::HeaderValue::from_static(ORIGIN),
        crate::auth::identity::Settings::default(),
        plugins,
        Some(crate::HostIdentity {
            project_session: |_, _, _| Value::Null,
            normalize_username: None,
            honor_sign_in_options: false,
            legacy_passkey_routes: false,
        }),
        crate::adapters::selected(),
    )
}

pub(super) async fn setup() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let database = Arc::new(
        libsql::Builder::new_local(dir.path().join("signup.db"))
            .build()
            .await
            .unwrap(),
    );
    let app = app(&database, username_with_signup()).await;
    let db = database.connect().unwrap();
    Fixture {
        _dir: dir,
        database,
        db,
        app,
    }
}

impl Fixture {
    pub fn with_display_order(&self, validation_order: UsernameValidationOrder) -> Router {
        self.app
            .clone()
            .layer(Extension(UsernameWriteOptions {
                normalize: |value| value.trim().to_ascii_lowercase(),
                validation_order: UsernameValidationOrder::AfterNormalization,
            }))
            .layer(Extension(UsernameDisplayOptions {
                normalize: |value| value.trim().to_ascii_uppercase(),
                validate: |value| {
                    !value.is_empty() && value.bytes().all(|b| b.is_ascii_uppercase())
                },
                validation_order,
            }))
    }

    pub async fn count(&self, table: &str) -> i64 {
        self.db
            .query(&format!("SELECT count(*) FROM {table}"), ())
            .await
            .unwrap()
            .next()
            .await
            .unwrap()
            .unwrap()
            .get(0)
            .unwrap()
    }

    pub async fn check_credential(&self, id: &str, username: &str, display: &str) {
        assert_eq!(Uuid::parse_str(id).unwrap().get_version_num(), 7);
        let row = self
            .db
            .query(
                "SELECT u.username,u.displayUsername,a.password,a.id FROM user u JOIN account a
             ON a.userId=u.id AND a.providerId='credential' AND a.accountId=u.id WHERE u.id=?",
                [id],
            )
            .await
            .unwrap()
            .next()
            .await
            .unwrap()
            .unwrap();
        assert_eq!(row.get::<String>(0).unwrap(), username);
        assert_eq!(row.get::<String>(1).unwrap(), display);
        assert!(credentials::verify_password(
            PASSWORD,
            Some(&row.get::<String>(2).unwrap())
        ));
        assert_eq!(
            Uuid::parse_str(&row.get::<String>(3).unwrap())
                .unwrap()
                .get_version_num(),
            7
        );
    }
}
