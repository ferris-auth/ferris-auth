use super::*;
mod change;
pub(in crate::provider::self_service) use change::{delete, update};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::provider::self_service) struct Key {
    id: Option<String>,
}

fn date(ms: i64) -> Result<String> {
    Ok(chrono::DateTime::from_timestamp_millis(ms)
        .ok_or(Denied)?
        .to_rfc3339_opts(chrono::SecondsFormat::Millis, true))
}

async fn records(
    tx: &Connection,
    a: &Account,
    cl: &Client,
    key: Option<&str>,
) -> Result<Vec<Value>> {
    let mut q = Query::select();
    q.columns([
        "id",
        "scopes",
        "createdAt",
        "updatedAt",
        "requestedUserInfoClaims",
    ])
    .from("oauthConsent")
    .and_where(Expr::col("userId").eq(a.user.as_str()))
    .and_where(Expr::col("clientId").eq(cl.id.as_str()))
    .and_where(Expr::col("referenceId").eq(a.organization.as_str()))
    .and_where(Expr::col("resources").eq(provision::list(&cl.resource)));
    if let Some(k) = key {
        q.and_where(Expr::col("id").eq(k));
    }
    let mut rows = db::read(tx, &q).await?;
    let mut out = Vec::new();
    while let Some(r) = rows.next().await? {
        let scopes: Vec<String> = serde_json::from_str(&r.get::<String>(1)?).map_err(|_| Denied)?;
        ensure(scopes.is_empty() || scopes.as_slice() == [cl.scope.as_str()])?;
        let claims = r
            .get::<Option<String>>(4)?
            .map(|raw| serde_json::from_str::<Vec<String>>(&raw))
            .transpose()
            .map_err(|_| Denied)?;
        out.push(
            json!({"id":r.get::<String>(0)?,"clientId":cl.id,"userId":a.user,
            "referenceId":a.organization,"resources":[cl.resource],"requestedUserInfoClaims":claims,"scopes":scopes,
            "createdAt":date(r.get(2)?)?,"updatedAt":date(r.get(3)?)?}),
        );
    }
    Ok(out)
}

pub(super) async fn list(State(s): State<Arc<Server>>, h: HeaderMap) -> Result<Response> {
    owner(&s, &h, async |tx, a, cl| {
        Ok(Json(records(tx, a, cl, None).await?).into_response())
    })
    .await
}

fn missing(id: &str) -> Response {
    absent(if id.is_empty() {
        "missing id parameter"
    } else {
        "no consent"
    })
}

pub(super) async fn get_one(
    State(s): State<Arc<Server>>,
    h: HeaderMap,
    Params(k): Params<Key>,
) -> Result<Response> {
    owner(&s, &h, async |tx, a, cl| {
        let Some(id) = k.id else {
            return Ok(required("query.id", "string"));
        };
        if id.is_empty() {
            return Ok(missing(""));
        }
        let item = records(tx, a, cl, Some(&id)).await?.pop();
        Ok(match item {
            Some(v) => Json(v).into_response(),
            None => missing(&id),
        })
    })
    .await
}

fn required(field: &str, kind: &str) -> Response {
    invalid(message(field, kind))
}
fn message(field: &str, kind: &str) -> String {
    format!("[{field}] Invalid input: expected {kind}, received undefined")
}
fn invalid(message: String) -> Response {
    (
        StatusCode::BAD_REQUEST,
        Json(json!({"code":"VALIDATION_ERROR","message":message})),
    )
        .into_response()
}
