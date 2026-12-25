#[cfg(feature = "sea-orm")]
#[path = "../tests/protocol/mod.rs"]
mod fixture;

#[cfg(all(unix, feature = "sea-orm"))]
fn main() {
    use std::os::unix::fs::FileTypeExt;
    // Synthetic material only. Refuse terminals and file redirection.
    if !std::fs::metadata("/dev/stdout").is_ok_and(|m| m.file_type().is_fifo()) {
        eprintln!("Pipe this example directly to the offline verifier");
        std::process::exit(2)
    }
    let out = exercise();
    serde_json::to_writer(std::io::stdout(), &out).unwrap()
}

#[cfg(all(unix, feature = "sea-orm"))]
#[tokio::main(flavor = "current_thread")]
async fn exercise() -> serde_json::Value {
    use fixture::*;
    let (_dir, _conn, app) = local().await;
    let cookie = login(&app).await;
    let access = issue(&app, &cookie).await;
    call(&app, &access, 200).await;
    let jwks = send(&app, "/api/auth/jwks", "", "", None).await.value();
    let session = send(&app, "/api/auth/token", &cookie, "", None)
        .await
        .value();
    assert!(session["token"].is_string());
    serde_json::json!({"jwks":jwks,"access":access,"session":session["token"]})
}
#[cfg(not(all(unix, feature = "sea-orm")))]
fn main() {
    eprintln!("Requires Unix and --features sea-orm");
}
