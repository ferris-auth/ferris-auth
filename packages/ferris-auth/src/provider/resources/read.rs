use super::*;
use crate::storage::Row;
use chrono::{DateTime, SecondsFormat};

fn render(r: Row) -> Result<Value> {
    let data = |i| {
        r.get::<Option<String>>(i)?
            .map(|v| serde_json::from_str::<Value>(&v).map_err(|_| Denied))
            .transpose()
    };
    let flag = |i| r.get::<Option<i64>>(i).map(|v| v.map(|b| b == 1));
    let date = |i| {
        r.get::<Option<i64>>(i)?
            .map(|v| {
                DateTime::from_timestamp_millis(v)
                    .map(|d| d.to_rfc3339_opts(SecondsFormat::Millis, true))
                    .ok_or(Denied)
            })
            .transpose()
    };
    Ok(json!({
        "id":r.get::<String>(0)?,"identifier":r.get::<String>(1)?,
        "name":r.get::<String>(2)?,"accessTokenTtl":r.get::<Option<i64>>(3)?,
        "refreshTokenTtl":r.get::<Option<i64>>(4)?,
        "signingAlgorithm":r.get::<Option<String>>(5)?,
        "signingKeyId":r.get::<Option<String>>(6)?,
        "allowedScopes":data(7)?,"customClaims":data(8)?,
        "dpopBoundAccessTokensRequired":flag(9)?,"disabled":flag(10)?,
        "createdAt":date(11)?,"updatedAt":date(12)?,
        "policyVersion":r.get::<Option<i64>>(13)?,"metadata":data(14)?
    }))
}

pub(super) async fn rows(
    c: &Connection,
    key: Option<&str>,
    allowed: impl Fn(&str) -> bool,
) -> Result<Vec<Value>> {
    let mut q = Query::select();
    q.columns([
        "id",
        "identifier",
        "name",
        "accessTokenTtl",
        "refreshTokenTtl",
        "signingAlgorithm",
        "signingKeyId",
        "allowedScopes",
        "customClaims",
        "dpopBoundAccessTokensRequired",
        "disabled",
        "createdAt",
        "updatedAt",
        "policyVersion",
        "metadata",
    ])
    .from("oauthResource");
    if let Some(k) = key {
        q.and_where(Expr::col("identifier").eq(k));
    }
    let mut rows = db::read(c, &q).await?;
    let mut out = vec![];
    while let Some(row) = rows.next().await? {
        if allowed(&row.get::<String>(1)?) {
            out.push(render(row)?);
        }
    }
    Ok(out)
}

pub(super) async fn find(c: &Connection, key: &str) -> Result<Option<Value>> {
    Ok(rows(c, Some(key), |_| true).await?.pop())
}

pub(super) async fn list(State(s): State<Arc<Server>>, h: HeaderMap) -> Result<Response> {
    admin(&s, &h, ResourceAction::List, None, async |c, a| {
        let allow = s.resources.ok_or(Denied)?;
        Ok(Json(rows(c, None, |k| allow(a, ResourceAction::Read, Some(k))).await?).into_response())
    })
    .await
}
pub(super) async fn get_one(
    State(s): State<Arc<Server>>,
    h: HeaderMap,
    Path(key): Path<String>,
) -> Result<Response> {
    admin(&s, &h, ResourceAction::Read, Some(&key), async |c, _| {
        Ok(match find(c, &key).await? {
            Some(value) => Json(value).into_response(),
            None => absent("resource", &key),
        })
    })
    .await
}
