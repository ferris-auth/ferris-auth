//! Independent signing authority. The host supplies key material at runtime.
pub use crate::storage::Connection;
use crate::storage::Database;
use crate::{Client, Request, Token, secure};
mod host;
use auth_sea_orm::sea_query::{Expr, ExprTrait, Query};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
};
pub use db::{one, run};
pub use guards::{bearer, ensure, no_store, origin, singleton};
pub use host::{Host, Lookup, Resolved};
use host::{Key, digest, now_millis, random_token};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{io, sync::Arc};
pub use tickets::binding as session_binding;
use uuid::Uuid;

mod access;
mod approve;
mod authorize;

mod claims;
mod client;
mod clients;
pub use clients::{ClientAction, ClientPolicy, ManagedClient};
mod confidential;
pub use confidential::{ConfidentialAction, ConfidentialPolicy, MachineGrant};
mod config;
mod db;
mod discovery;
mod exchange;
mod guards;
mod mount;
mod oidc;
mod optional;
mod provision;

mod resources;
pub use resources::{ResourceAction, ResourceCommand, ResourcePolicy};
mod self_service;

mod tickets;
pub use config::{Account, Service};
use db::write;
use guards::*;

pub struct Server {
    config: Service,
    db: Arc<Database>,
    browser: String,
}
impl std::ops::Deref for Server {
    type Target = Service;
    fn deref(&self) -> &Service {
        &self.config
    }
}
impl Server {
    fn connection(&self) -> Result<Connection> {
        Ok(self.db.connect()?)
    }
    fn client(&self) -> Result<&Client> {
        self.client.as_deref().ok_or(Denied)
    }
}
fn id() -> String {
    Uuid::now_v7().to_string()
}
fn fail() -> io::Error {
    io::Error::other("Invalid provider configuration")
}
#[derive(Debug)]
pub struct Denied;
pub type Result<T> = std::result::Result<T, Denied>;
impl From<libsql::Error> for Denied {
    fn from(_: libsql::Error) -> Self {
        Denied
    }
}
impl IntoResponse for Denied {
    fn into_response(self) -> Response {
        (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"invalid_request"})),
        )
            .into_response()
    }
}
