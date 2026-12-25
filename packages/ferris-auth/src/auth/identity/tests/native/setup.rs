use super::*;

pub(in crate::auth::identity::tests) async fn setup()
-> (tempfile::TempDir, Router, Connection, String) {
    configured(OrganizationOptions {
        teams: true,
        ..Default::default()
    })
    .await
}
pub(in crate::auth::identity::tests) async fn configured(
    options: OrganizationOptions,
) -> (tempfile::TempDir, Router, Connection, String) {
    install_fixture(options, false).await
}

pub(super) async fn install_fixture(
    options: OrganizationOptions,
    unselected: bool,
) -> (tempfile::TempDir, Router, Connection, String) {
    install(
        options,
        if unselected {
            Profile::Nullable
        } else {
            Profile::Strict
        },
    )
    .await
}

pub(super) async fn advisory_fixture(
    options: OrganizationOptions,
) -> (tempfile::TempDir, Router, Connection, String) {
    install(options, Profile::AdvisoryTeam).await
}

#[derive(Clone, Copy)]
enum Profile {
    Strict,
    Nullable,
    AdvisoryTeam,
}

async fn install(
    options: OrganizationOptions,
    layout: Profile,
) -> (tempfile::TempDir, Router, Connection, String) {
    let dir = tempfile::tempdir().unwrap();
    let db = Arc::new(
        libsql::Builder::new_local(dir.path().join("test.db"))
            .build()
            .await
            .unwrap(),
    );
    drop(build(options, &db, layout).await);
    insert_admin(
        selected(),
        &db,
        "fixture".into(),
        "test@example.test".into(),
        hash_password(PASSWORD).unwrap(),
    )
    .await
    .unwrap();
    let conn = db.connect().unwrap();
    assert!(full().build(db.clone(), config()).await.is_err());
    let different = OrganizationOptions {
        active_teams: !options.active_teams,
        ..options
    };
    assert!(
        profile(different)
            .build_native_sqlite(db.clone(), config())
            .await
            .is_err()
    );
    let app = build(options, &db, layout).await;
    // Shared HTTP fixtures use relative paths. Exercise the actual public router.
    let app = Router::new()
        .fallback_service(app)
        .layer(axum::middleware::map_request(
            |mut request: axum::extract::Request| async move {
                *request.uri_mut() = format!("/api/auth{}", request.uri()).parse().unwrap();
                request
            },
        ));
    let r = post(
        &app,
        "",
        LOGIN,
        json!({"username":"FIXTURE","password":PASSWORD}),
    )
    .await;
    assert_eq!(r.status(), 200);
    let cookie = r.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    (dir, app, conn, cookie)
}

async fn build(
    options: OrganizationOptions,
    db: &Arc<libsql::Database>,
    layout: Profile,
) -> Router {
    let builder = profile(options);
    let db = db.clone();
    let config = config();
    match layout {
        Profile::Strict => builder.build_native_sqlite(db, config).await,
        Profile::Nullable => {
            builder
                .build_native_sqlite_allow_unselected(db, config)
                .await
        }
        Profile::AdvisoryTeam => builder.build_native_sqlite_advisory_team(db, config).await,
    }
    .unwrap()
}
