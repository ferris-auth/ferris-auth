//! Host adapters for session JWTs and MCP. OAuth routes live in the provider crate.
use crate::{
    auth::{cookie::session_digest, now_millis},
    plugins::jwt::Key,
    storage::Database,
};
use auth_oauth_provider::{provider as oauth, secure};
use auth_sea_orm::sea_query::{Expr, ExprTrait, Query};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
};
pub use oauth::{
    Account, ClientAction, ClientPolicy, ConfidentialAction, ConfidentialPolicy, Connection,
    MachineGrant, ManagedClient, ResourceAction, ResourceCommand, ResourcePolicy,
};
use oauth::{Denied, Result, bearer, ensure, no_store, one, origin, singleton};
use serde_json::{Value, json};
use std::{io, sync::Arc};

mod browser;
mod config;
mod discovery;
mod mount;
mod resource;
mod session;
mod tools;
pub use config::Service;
pub use resource::{McpRequest, ProtectedHandler};
pub use tools::{Tool, ToolResult};

struct Server {
    config: Service,
    db: Arc<Database>,
    oauth: Arc<oauth::Server>,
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
}
fn fail() -> io::Error {
    io::Error::other("Invalid provider configuration")
}
