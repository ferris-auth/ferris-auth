//! Disposable, process-local synthetic contract runner.
#[path = "parity/metadata.rs"]
mod metadata;
use axum::{
    body::{Body, to_bytes},
    http::Request,
};
use better_auth::{Builder, Config, bootstrap, plugins::*};
use serde_json::{Value, json};
use std::{
    io::{self, BufRead},
    sync::Arc,
};
use tower::ServiceExt;
const ORIGIN: &str = "https://console.example.test";

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let dir = tempfile::tempdir().unwrap();
    let db = Arc::new(
        libsql::Builder::new_local(dir.path().join("fixture.db"))
            .build()
            .await
            .unwrap(),
    );
    let mut builder = Builder::default();
    for p in [
        username(),
        admin(),
        organization(true),
        api_key(vec![KeyConfig::User, KeyConfig::Organization]),
        last_login_method(),
    ] {
        builder = builder.plugin(p).unwrap();
    }
    let app = builder
        .build(
            db.clone(),
            Config {
                origin: ORIGIN.into(),
                factor_keyring: None,
                turnstile: None,
            },
        )
        .await
        .unwrap();
    bootstrap(
        &db,
        "sample",
        "sample@example.invalid",
        "offline-fixture-only",
    )
    .await
    .unwrap();
    let c = db.connect().unwrap();
    c.execute(
        "UPDATE user SET role='user',name='Sample',emailVerified=1",
        (),
    )
    .await
    .unwrap();

    let mut keys = metadata::Metadata::default();
    let mut jar = String::new();
    for line in io::stdin().lock().lines() {
        let q: Value = serde_json::from_str(&line.unwrap()).unwrap_or_default();
        if let Some(action) = q["action"].as_str() {
            let sql = match action {
                "revoke" => "DELETE FROM session",
                "ban" => "UPDATE user SET banned=1",
                "leave" => "DELETE FROM member",
                _ => {
                    println!("{}", json!({"unsupported":true}));
                    continue;
                }
            };
            println!("{}", json!({"ok":c.execute(sql,()).await.unwrap()==1}));
            continue;
        }
        let mut req = Request::builder()
            .method(q["method"].as_str().unwrap_or("GET"))
            .uri(q["path"].as_str().unwrap_or("/"))
            .header("cookie", q["cookie"].as_str().unwrap_or(&jar))
            .header("content-type", "application/json");
        if let Some(origin) = q.get("origin").map_or(Some(ORIGIN), Value::as_str) {
            req = req.header("origin", origin)
        }
        let Ok(request) = req.body(Body::from(q["body"].to_string())) else {
            println!("{}", json!({"unsupported":true}));
            continue;
        };
        let res = app.clone().oneshot(request).await.unwrap();
        let status = res.status().as_u16();
        if matches!(status, 404 | 405) {
            println!("{}", json!({"unsupported":true}));
            continue;
        }
        let cookie = res
            .headers()
            .get("set-cookie")
            .and_then(|h| h.to_str().ok());
        let clear = cookie.is_some_and(|v| v.contains("Max-Age=0"));
        if let Some(s) = cookie {
            jar = if clear {
                String::new()
            } else {
                s.split(';').next().unwrap().into()
            }
        }
        let set = cookie.is_some();
        let data = to_bytes(res.into_body(), 65536).await.unwrap();
        let mut body: Value = serde_json::from_slice(&data).unwrap_or_default();
        if status == 200 {
            keys.validate(q["path"].as_str().unwrap_or(""), &body)
                .expect("invalid synthetic API key metadata");
        }
        metadata::clean(&mut body);
        println!(
            "{}",
            json!({"status":status,"body":body,"cookieSet":set && !clear,"cookieCleared":clear})
        );
    }
}
