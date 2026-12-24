use super::*;
use auth_sea_orm::sea_query::OnConflict;

pub(super) async fn add(
    State(s): State<Arc<Server>>,
    h: HeaderMap,
    Path((key, client)): Path<(String, String)>,
) -> Result<Response> {
    admin(
        &s,
        &h,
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
            let mut ins = Query::insert();
            ins.into_table("oauthClientResource")
                .columns(["id", "clientId", "resourceId", "createdAt"])
                .values_panic([
                    id().into(),
                    client.as_str().into(),
                    key.as_str().into(),
                    now_millis().into(),
                ])
                .on_conflict(
                    OnConflict::columns(["clientId", "resourceId"])
                        .do_nothing()
                        .to_owned(),
                );
            let mut out = json!({"linked":true});
            if db::count(tx, &ins).await? == 0 {
                out["alreadyLinked"] = json!(true);
            }
            Ok(Json(out).into_response())
        },
    )
    .await
}
pub(super) async fn remove(
    State(s): State<Arc<Server>>,
    h: HeaderMap,
    Path((key, client)): Path<(String, String)>,
) -> Result<Response> {
    admin(
        &s,
        &h,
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
