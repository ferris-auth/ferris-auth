use super::*;
use ClientAction::*;
use axum::extract::Query as Params;

pub(in crate::provider) fn routes(r: Router<Arc<Server>>) -> Router<Arc<Server>> {
    r.route("/api/auth/oauth2/get-client", get(read_one))
        .route("/api/auth/oauth2/get-clients", get(many))
        .route("/api/auth/oauth2/create-client", post(create))
        .route("/api/auth/oauth2/register", post(register))
        .route("/api/auth/oauth2/update-client", post(update))
        .route("/api/auth/oauth2/delete-client", post(delete))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Target {
    client_id: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Edit {
    client_id: String,
    update: Value,
}

async fn read_one(
    State(s): State<Arc<Server>>,
    h: HeaderMap,
    Params(k): Params<Target>,
) -> Result<Response> {
    run(
        &s,
        &s.connection()?,
        &h,
        Read,
        Some(&k.client_id),
        Value::Null,
    )
    .await
}
async fn many(State(s): State<Arc<Server>>, h: HeaderMap) -> Result<Response> {
    run(&s, &s.connection()?, &h, List, None, Value::Null).await
}
async fn create(
    State(s): State<Arc<Server>>,
    h: HeaderMap,
    Json(v): Json<Value>,
) -> Result<Response> {
    run(&s, &s.connection()?, &h, Create, None, v).await
}
async fn update(
    State(s): State<Arc<Server>>,
    h: HeaderMap,
    Json(k): Json<Edit>,
) -> Result<Response> {
    run(
        &s,
        &s.connection()?,
        &h,
        Update,
        Some(&k.client_id),
        k.update,
    )
    .await
}
async fn delete(
    State(s): State<Arc<Server>>,
    h: HeaderMap,
    Json(k): Json<Target>,
) -> Result<Response> {
    run(
        &s,
        &s.connection()?,
        &h,
        Delete,
        Some(&k.client_id),
        Value::Null,
    )
    .await
}

impl Service {
    /// Allow session-authenticated public client registration. Requires an
    /// explicit client policy. No anonymous or machine grant is implied.
    pub fn dynamic_registration(mut self) -> Self {
        self.dynamic = true;
        self
    }
}
async fn register(
    State(s): State<Arc<Server>>,
    h: HeaderMap,
    Json(v): Json<Value>,
) -> Result<Response> {
    if !s.dynamic {
        return Ok((
            StatusCode::FORBIDDEN,
            Json(json!({
                "error":"access_denied","error_description":"Client registration is disabled"
            })),
        )
            .into_response());
    }
    if !h.contains_key("cookie") {
        return Ok((
            StatusCode::UNAUTHORIZED,
            [("www-authenticate", "Bearer")],
            Json(json!({"error_description":"Authentication required for client registration"})),
        )
            .into_response());
    }
    ensure(v["token_endpoint_auth_method"] == "none")?;
    run(&s, &s.connection()?, &h, Create, None, v).await
}
