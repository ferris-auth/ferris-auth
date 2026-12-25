use super::*;
mod messages;
mod response;
use response::{api_error, organization_advisory_route};
pub(crate) use messages::message as error_message;
use crate::adapters::Adapter;
use crate::auth::schema::StandaloneSchema;
use axum::{
    Json,
    extract::{Request, State},
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};

mod registration;
mod nullable_selection;
pub(super) use registration::routes;
async fn dispatch(State(auth): State<Arc<Auth>>, req: Request) -> AuthResult<Response> {
    let schema = req.extensions().get::<StandaloneSchema>().copied().unwrap_or_default();
    if auth.managed.is_none() && schema.unselected && nullable_selection::matches(req.uri().path()) {
        return nullable_selection::dispatch(&auth, req).await;
    }
    let session = session::session_for_headers(&auth, req.headers())
        .await?
        .ok_or_else(identity::denied)?
        .session;
    let path = req.uri().path().to_owned();
    let invalid = || (StatusCode::BAD_REQUEST, "Invalid request");
    let input: Value = if req.method() == axum::http::Method::GET {
        axum::extract::Query::<std::collections::HashMap<String, String>>::try_from_uri(req.uri())
            .map(|q| json!(q.0))
            .map_err(|_| invalid())?
    } else {
        let bytes = axum::body::to_bytes(req.into_body(), 4096)
            .await
            .map_err(|_| invalid())?;
        serde_json::from_slice(&bytes).map_err(|_| invalid())?
    };
    if !input.is_object() {
        return Err(invalid());
    }
    if path.starts_with("/api-key/") && !auth.plugins.key(input["configId"].as_str().unwrap_or(""))
    {
        return Err(invalid());
    }
    let db = auth.database.connect().map_err(unavailable)?;
    let organization = Organization::configured(auth.plugins.organization_options().unwrap_or_default())
        .team_dates(schema.dates);
    Ok(
        match execute(
            auth.adapter,
            &db,
            &session.id,
            &path,
            input,
            organization,
            auth.managed.is_none(),
            schema,
        )
        .await
        {
            Ok(value) => Json(value).into_response(),
            Err(e) => api_error(e),
        },
    )
}
async fn execute(
    adapter: Adapter,
    db: &Connection,
    session: &str,
    path: &str,
    mut body: Value,
    organization: Configured,
    standalone: bool,
    schema: StandaloneSchema,
) -> Result<Value, ApiError> {
    if path.starts_with("/api-key/") {
        let call = if standalone && schema.manual_key_disable {
            auth_api_key::call_standalone_with(adapter.key_compiler(), db, session, path, body).await
        } else {
            auth_api_key::call_with(adapter.key_compiler(), db, session, path, body).await
        };
        return call
            .map_err(|e| ApiError {
                code: e.code,
                status: e.status,
            });
    }
    if standalone && path == "/organization/get-full-organization" {
        return organization.full_details_with(adapter, db, session, body).await;
    }
    if standalone && path == "/organization/set-active" {
        return organization.select_with(adapter, db, session, body).await;
    }
    if standalone
        && path == "/organization/set-active-team"
        && let Some(fields) = body.as_object_mut()
        && fields.get("teamId").and_then(Value::as_str) == Some("")
    {
        fields.remove("teamId");
    }
    if standalone && schema.advisory_team && organization_advisory_route(path) {
        return organization.advisory_team_with(adapter, db, session, path, body).await;
    }
    organization.call_with(adapter, db, session, path, body).await
}
use crate::plugins::organization::{ApiError, Configured, Organization};
use crate::storage::Connection;


pub(super) fn mount_management(r: Router<Arc<Auth>>, p: &auth_core::Registry) -> Router<Arc<Auth>> {
    r.merge(routes(p)).merge(super::admin::routes::router(p))
}
