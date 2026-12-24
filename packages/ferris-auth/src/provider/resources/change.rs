use super::*;
use record::{FIELDS, fields};

pub(super) async fn create(
    State(s): State<Arc<Server>>,
    h: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Response> {
    let k = body["identifier"].as_str().ok_or(Denied)?;
    admin(&s, &h, ResourceAction::Create, Some(k), async |tx, _| {
        if secure(k).is_none() {
            return Ok((
                StatusCode::BAD_REQUEST,
                Json(json!({"error":"invalid_target"})),
            )
                .into_response());
        }
        let mut q = Query::insert();
        let now = now_millis();
        let mut values = fields(&body, None, k)?;
        values.extend([id().into(), k.into(), now.into(), now.into()]);
        q.into_table("oauthResource")
            .columns(
                FIELDS
                    .into_iter()
                    .chain(["id", "identifier", "createdAt", "updatedAt"]),
            )
            .values_panic(values.into_iter().map(Into::into));
        write(tx, &q).await?;
        Ok((
            StatusCode::CREATED,
            Json(read::find(tx, k).await?.ok_or(Denied)?),
        )
            .into_response())
    })
    .await
}

pub(super) async fn update(
    State(s): State<Arc<Server>>,
    h: HeaderMap,
    Path(k): Path<String>,
    Json(body): Json<Value>,
) -> Result<Response> {
    admin(&s, &h, ResourceAction::Update, Some(&k), async |tx, _| {
        let Some(old) = read::find(tx, &k).await? else {
            return Ok(absent("resource", &k));
        };
        let mut q = Query::update();
        q.table("oauthResource")
            .value("updatedAt", now_millis())
            .and_where(Expr::col("id").eq(old["id"].as_str().ok_or(Denied)?))
            .and_where(Expr::col("identifier").eq(k.as_str()));
        let rev = Expr::col("policyVersion");
        q.and_where(match old["policyVersion"].as_i64() {
            Some(v) => rev.eq(v),
            None => rev.is_null(),
        });
        for (col, val) in FIELDS.into_iter().zip(fields(&body, Some(&old), &k)?) {
            q.value(col, val);
        }
        write(tx, &q).await?;
        Ok(Json(read::find(tx, &k).await?.ok_or(Denied)?).into_response())
    })
    .await
}

pub(super) async fn remove(
    State(s): State<Arc<Server>>,
    h: HeaderMap,
    Path(k): Path<String>,
) -> Result<Response> {
    admin(&s, &h, ResourceAction::Delete, Some(&k), async |tx, _| {
        let mut q = Query::delete();
        q.from_table("oauthResource")
            .and_where(Expr::col("identifier").eq(k.as_str()));
        if db::count(tx, &q).await? == 0 {
            return Ok(absent("resource", &k));
        }
        Ok(Json(json!({"deleted":true})).into_response())
    })
    .await
}
