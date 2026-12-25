use axum::{
    Router,
    body::Body,
    http::{Request, header},
};
use ferris_auth::{Builder, Config, Postgres, adapters::SeaOrmAdapter, plugins::*};
use sea_orm::{DbBackend, Statement};
use serde_json::Value;
use tower::ServiceExt;

const ORIGIN: &str = "https://console.example.test";
pub(super) const PASSWORD: &str = "synthetic postgres last login fixture";
pub(super) const HINT: &str = "__Host-better-auth.last_used_login_method";

pub(super) fn profile(store: bool) -> Builder {
    let options = LastLoginOptions {
        store_in_database: store,
        ..Default::default()
    };
    [
        username(),
        admin(),
        organization(false),
        last_login_method_with(options),
    ]
    .into_iter()
    .fold(Builder::default().adapter(SeaOrmAdapter), |b, p| {
        b.plugin(p).unwrap()
    })
}

pub(super) fn config() -> Config {
    Config {
        origin: ORIGIN.into(),
        factor_keyring: None,
        turnstile: None,
    }
}

pub(super) async fn request(
    app: &Router,
    method: &str,
    path: &str,
    cookie: &str,
    data: Value,
) -> axum::response::Response {
    let request = Request::builder()
        .method(method)
        .uri(format!("/api/auth/{path}"))
        .header(header::ORIGIN, ORIGIN)
        .header(header::COOKIE, cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(data.to_string()))
        .unwrap();
    app.clone().oneshot(request).await.unwrap()
}

pub(super) async fn read<T: auth_core::transport::Decode>(db: &Postgres, sql: &str) -> T {
    db.connection()
        .unwrap()
        .query_pg(Statement::from_string(DbBackend::Postgres, sql))
        .await
        .unwrap()
        .next()
        .await
        .unwrap()
        .unwrap()
        .get(0)
        .unwrap()
}

pub(super) async fn stored(db: &Postgres) -> Option<String> {
    read(db, r#"SELECT "lastLoginMethod" FROM "user""#).await
}

pub(super) fn cookies(response: &axum::response::Response) -> impl Iterator<Item = &str> {
    response
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .map(|v| v.to_str().unwrap())
}
