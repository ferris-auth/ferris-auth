use super::*;
use ClientAction::*;
use axum::extract::Query as Params;

pub(in crate::provider) fn routes(r: Router<Arc<Server>>) -> Router<Arc<Server>> {
    r.route("/api/auth/oauth2/get-client", get(read_one))
        .route("/api/auth/oauth2/get-clients", get(many))
        .route("/api/auth/oauth2/create-client", post(create))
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
