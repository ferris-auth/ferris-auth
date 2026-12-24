use super::{
    input::{bad, validate},
    *,
};
use auth_core::{
    Registry,
    storage::admin::{Field, Op, Plan},
    username::UsernameValidationOrder,
};
use axum::response::IntoResponse;
use serde_json::{Value, json};

fn lookup_name(plugins: &Registry, value: &str) -> Result<String, Response> {
    let Some(options) = plugins.username_availability() else {
        return validate(value);
    };
    if options.validation_order == UsernameValidationOrder::BeforeNormalization {
        validate(value)?;
    }
    // Both modes keep the database lookup inside the supported canonical namespace.
    validate(&(options.normalize)(value))
}

pub(super) async fn available(
    State(auth): State<Arc<Auth>>,
    Json(body): Json<Value>,
) -> AuthResult<Response> {
    let Some(value) = body["username"].as_str() else {
        return Ok(bad("username", body.get("username"), "string"));
    };
    let name = match lookup_name(&auth.plugins, value) {
        Ok(name) => name,
        Err(e) => return Ok(e),
    };
    let plan = Plan {
        filter: Some((Field::Username, false, name)),
        ..Plan::default()
    };
    let db = auth.database.connect().map_err(unavailable)?;
    let row = auth
        .adapter
        .query(&db, crate::adapters::Operation::Admin(Op::Count(&plan)))
        .await
        .map_err(unavailable)?
        .next()
        .await
        .map_err(unavailable)?
        .ok_or_else(|| unavailable("Missing count"))?;
    Ok(Json(json!({"available":row.get::<i64>(0).map_err(unavailable)? == 0})).into_response())
}
