use super::*;
use axum::Router;
use uuid::Uuid;

pub(super) async fn setup() -> (
    tempfile::TempDir,
    libsql::Connection,
    Router,
    String,
    String,
) {
    let folder = tempfile::tempdir().unwrap();
    let db = Arc::new(
        libsql::Builder::new_local(folder.path().join("update.db"))
            .build()
            .await
            .unwrap(),
    );
    let adapter = crate::adapters::selected();
    let app = crate::Builder::default()
        .adapter(adapter)
        .plugin(username())
        .unwrap()
        .plugin(admin())
        .unwrap()
        .plugin(organization(false))
        .unwrap()
        .build(
            db.clone(),
            crate::Config {
                origin: "https://console.example.test".into(),
                factor_keyring: None,
                turnstile: None,
            },
        )
        .await
        .unwrap();
    let password = "synthetic username fixture password";
    crate::bootstrap_with(adapter, &db, "chief", "chief@example.test", password)
        .await
        .unwrap();
    let conn = db.connect().unwrap();
    let other = Uuid::now_v7().to_string();
    conn.execute(
        "INSERT INTO user (id,name,email,emailVerified,username,role,createdAt,updatedAt)
         VALUES (?,'Other','other@example.test',1,'other','user',1,1)",
        [other.as_str()],
    )
    .await
    .unwrap();
    let reply = request(
        &app,
        Method::POST,
        "/api/auth/sign-in/username",
        "",
        Some(json!({"username":"chief","password":password})),
    )
    .await;
    assert_eq!(reply.status(), 200);
    let cookie = reply
        .headers()
        .get_all("set-cookie")
        .iter()
        .find_map(|v| {
            let first = v.to_str().ok()?.split(';').next()?;
            first
                .starts_with("__Host-better-auth.session_token=")
                .then_some(first)
        })
        .unwrap()
        .to_owned();

    (folder, conn, app, other, cookie)
}
