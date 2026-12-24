use super::*;
use metadata::{COLS, FIELDS, validate};
async fn result(
    tx: &Connection,
    org: &str,
    key: &str,
    admin: bool,
    created: bool,
    resource: Option<&str>,
) -> Result<Response> {
    let mut item = read::all(tx, org, Some(key)).await?.pop().ok_or(Denied)?;
    if admin {
        item["client_credentials_scopes"] = json!([]);
        if created {
            item["resources"] = json!(resource.into_iter().collect::<Vec<_>>());
        }
    }
    let status = if created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(item)).into_response())
}
pub(super) async fn create(
    tx: &Connection,
    org: &str,
    mut input: Value,
    cl: &Client,
    admin: bool,
    default: Option<(ResourcePolicy, &Account)>,
) -> Result<Response> {
    let key = random_token();
    if let Some((policy, account)) = default {
        if !policy(account, ResourceAction::Link(&key), Some(&cl.resource)) {
            return Ok(StatusCode::UNAUTHORIZED.into_response());
        }
        if let Some(resources) = input.as_object_mut().ok_or(Denied)?.remove("resources") {
            ensure(resources.as_array().is_some_and(Vec::is_empty))?;
        }
        resources::require_active(tx, &cl.resource, &cl.scope).await?;
    }
    let mut fields = validate(cl, None, &input, admin)?;
    fields.extend([
        id().into(),
        key.as_str().into(),
        org.into(),
        now_millis().into(),
        "none".into(),
        true.into(),
        false.into(),
        provision::list("authorization_code").into(),
        provision::list("code").into(),
    ]);
    let mut q = Query::insert();
    q.into_table("oauthClient")
        .columns(FIELDS.into_iter().chain(COLS).chain([
            "id",
            "clientId",
            "referenceId",
            "createdAt",
            "tokenEndpointAuthMethod",
            "requirePKCE",
            "skipConsent",
            "grantTypes",
            "responseTypes",
        ]))
        .values_panic(fields.into_iter().map(Into::into));
    write(tx, &q).await?;
    let resource = default.map(|_| cl.resource.as_str());
    if let Some(resource) = resource {
        ensure(resources::insert_link(tx, resource, &key).await? == 1)?;
    }
    result(tx, org, &key, admin, true, resource).await
}

pub(super) async fn update(
    tx: &Connection,
    org: &str,
    old: Value,
    input: Value,
    cl: &Client,
    admin: bool,
) -> Result<Response> {
    let key = old["client_id"].as_str().ok_or(Denied)?;
    let mut q = Query::update();
    q.table("oauthClient")
        .and_where(Expr::col("clientId").eq(key))
        .and_where(Expr::col("referenceId").eq(org))
        .and_where(Expr::col("userId").is_null());
    for (k, v) in FIELDS
        .into_iter()
        .chain(COLS)
        .zip(validate(cl, Some(&old), &input, admin)?)
    {
        q.value(k, v);
    }
    write(tx, &q).await?;
    result(tx, org, key, admin, false, None).await
}

pub(super) async fn remove(tx: &Connection, org: &str, key: &str) -> Result<Response> {
    let mut q = Query::delete();
    q.from_table("oauthClient")
        .and_where(Expr::col("clientId").eq(key))
        .and_where(Expr::col("referenceId").eq(org))
        .and_where(Expr::col("userId").is_null());
    write(tx, &q).await?;
    Ok(StatusCode::OK.into_response())
}
