//! Build a disposable router and check anonymous access without opening a port.
use axum::{
    body::{Body, to_bytes},
    http::Request,
};
use better_auth::{
    Builder, Config,
    plugins::{admin, organization, username},
};
use std::sync::Arc;
use tower::ServiceExt;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let db = libsql::Builder::new_local(dir.path().join("demo.db"))
        .build()
        .await?;
    let origin = "https://example.test";
    let router = Builder::default()
        .plugin(username())?
        .plugin(admin())?
        .plugin(organization(false))?
        .build(
            Arc::new(db),
            Config {
                origin: origin.into(),
                factor_keyring: None,
                turnstile: None,
            },
        )
        .await?;
    let request = Request::get("/api/auth/get-session")
        .header("Origin", origin)
        .body(Body::empty())?;
    let response = router.oneshot(request).await?;
    assert_eq!(response.status(), 200);
    assert_eq!(to_bytes(response.into_body(), 64).await?.as_ref(), b"null");
    println!("Anonymous session returned null");
    Ok(())
}
