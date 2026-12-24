//! Independent signing authority. The host supplies key material at runtime.
pub use crate::storage::Connection;
use crate::{
    auth::{
        cookie::{digest, random_token, session_digest},
        now_millis,
    },
    plugins::jwt::Key,
    storage::Database,
};
use auth_oauth_provider::{Client, Request, Token, secure};
use auth_sea_orm::sea_query::{Expr, ExprTrait, Query};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{io, sync::Arc};
use uuid::Uuid;

mod access;
mod approve;
mod authorize;
mod browser;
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
mod resource;
pub use resource::{McpRequest, ProtectedHandler};
mod resources;
pub use resources::{ResourceAction, ResourceCommand, ResourcePolicy};
mod self_service;
mod session;
mod tickets;
pub use config::{Account, Service, Tool, ToolResult};
use db::{one, write};
use guards::*;

struct Server {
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
struct Denied;
type Result<T> = std::result::Result<T, Denied>;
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
