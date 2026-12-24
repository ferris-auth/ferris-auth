use super::{Auth, now_millis, read_user, unavailable};
use crate::adapters::Operation;
use auth_api_key::{ApiError, KeyPolicy};
use auth_core::Registry;
use axum::{
    Json,
    http::{Extensions, HeaderMap, Method, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};

/// Trusted standalone opt-in for request-scoped API-key identities.
#[derive(Clone, Copy)]
pub struct ApiKeyRequestSessions {
    /// The fixed organization in which the key must currently be eligible.
    pub organization_id: uuid::Uuid,
    /// Also allow listing the one bound organization.
    pub allow_organization_list: bool,
}

pub(crate) fn validate(
    options: Option<ApiKeyRequestSessions>,
    plugins: &Registry,
) -> std::io::Result<()> {
    if let Some(options) = options
        && (!plugins.key("user")
            || !plugins.has("organization")
            || options.organization_id.get_version_num() != 7)
    {
        return Err(std::io::Error::other(
            "API-key request sessions require a user key config and a UUIDv7 organization",
        ));
    }
    Ok(())
}

pub(super) async fn intercept(
    auth: &Auth,
    extensions: &Extensions,
    method: &Method,
    path: &str,
    headers: &HeaderMap,
) -> Option<Response> {
    let options = (*extensions.get::<Option<ApiKeyRequestSessions>>()?)?;
    if auth.managed.is_some() || *method != Method::GET {
        return None;
    }
    let listing = path == "/organization/list" && options.allow_organization_list;
    if path != "/get-session" && !listing {
        return None;
    }
    let mut keys = headers.get_all("x-api-key").iter();
    let key = keys.next()?.to_str().ok().filter(|key| {
        key.len() == 64
            && key
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    });
    let Some(key) = key.filter(|_| keys.next().is_none()) else {
        return Some(failure(ApiError {
            status: 403,
            code: "INVALID_API_KEY",
        }));
    };
    let org = options.organization_id.to_string();
    let result = respond(auth, key, &org, listing, headers).await;
    Some(match result {
        Ok(body) => Json(body).into_response(),
        Err(error) => failure(error),
    })
}

async fn respond(
    auth: &Auth,
    key: &str,
    org: &str,
    listing: bool,
    headers: &HeaderMap,
) -> Result<Value, ApiError> {
    let db = auth.database.connect()?;
    let policy = KeyPolicy {
        refill: true,
        ..KeyPolicy::default()
    };
    let mut body = policy.with_verified_user_key(
        auth.adapter.key_compiler(), &db, key, org,
        async |transaction: &crate::storage::Connection, result: Value| {
            let record = &result["key"];
            let reference = record["referenceId"].as_str().ok_or_else(invalid_reference)?;
            let user = auth.adapter
                .one(transaction, Operation::ById(false, reference, now_millis()), read_user)
                .await?
                .ok_or_else(invalid_reference)?;
            if listing {
                return scoped_organizations(auth, transaction, &user.id, org).await;
            }
            let now = chrono::DateTime::from_timestamp_millis(now_millis())
                .ok_or(libsql::Error::InvalidColumnType)?
                .to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
            let expires = record["expiresAt"].as_str().ok_or_else(invalid_reference)?;
            Ok(json!({"user":user,"session":{
                "id":record["id"],"userId":reference,
                "createdAt":now,"updatedAt":now,"expiresAt":expires,
                "ipAddress":null,"userAgent":headers.get(header::USER_AGENT).and_then(|v| v.to_str().ok())
            }}))
        },
    ).await?;
    if !listing {
        body["session"]["token"] = json!(key);
    }
    Ok(body)
}

mod response;
use response::{failure, invalid_reference, scoped_organizations};
