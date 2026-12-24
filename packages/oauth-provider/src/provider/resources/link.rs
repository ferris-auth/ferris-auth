use super::*;
use auth_sea_orm::sea_query::OnConflict;

pub(super) async fn add(ctx: Context<'_>, key: String, client: String) -> Result<Response> {
    admin(
        ctx,
        ResourceAction::Link(&client),
        Some(&key),
        async |tx, _| {
            if read::find(tx, &key).await?.is_none() {
                return Ok(absent("resource", &key));
            }
            let mut q = Query::select();
            q.column("id")
                .from("oauthClient")
                .and_where(Expr::col("clientId").eq(client.as_str()));
            if db::read(tx, &q).await?.next().await?.is_none() {
                return Ok(absent("client", &client));
            }
            let mut out = json!({"linked":true});
            if insert(tx, &key, &client).await? == 0 {
                out["alreadyLinked"] = json!(true);
            }
            Ok(Json(out).into_response())
        },
    )
    .await
}
pub(in crate::provider) async fn insert(tx: &Connection, key: &str, client: &str) -> Result<u64> {
    let mut ins = Query::insert();
    ins.into_table("oauthClientResource")
        .columns(["id", "clientId", "resourceId", "createdAt"])
        .values_panic([id().into(), client.into(), key.into(), now_millis().into()])
        .on_conflict(
            OnConflict::columns(["clientId", "resourceId"])
                .do_nothing()
                .to_owned(),
        );
    db::count(tx, &ins).await
}

pub(in crate::provider) async fn require_active(
    tx: &Connection,
    resource: &str,
    scope: &str,
) -> Result<()> {
    let record = read::find(tx, resource).await?.ok_or(Denied)?;
    ensure(
        record["disabled"] == false
            && record["allowedScopes"]
                .as_array()
                .is_some_and(|scopes| scopes.iter().any(|allowed| allowed.as_str() == Some(scope))),
    )
}

pub(super) async fn remove(ctx: Context<'_>, key: String, client: String) -> Result<Response> {
    admin(
        ctx,
        ResourceAction::Unlink(&client),
        Some(&key),
        async |tx, _| {
            let mut q = Query::delete();
            q.from_table("oauthClientResource")
                .and_where(Expr::col("clientId").eq(client.as_str()))
                .and_where(Expr::col("resourceId").eq(key.as_str()));
            db::count(tx, &q).await?;
            Ok(Json(json!({"unlinked":true})).into_response())
        },
    )
    .await
}
