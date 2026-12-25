use super::*;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::provider::self_service) struct Edit {
    id: Option<String>,
    update: Option<Scopes>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scopes {
    scopes: Vec<String>,
}

pub(in crate::provider::self_service) async fn update(
    State(s): State<Arc<Server>>,
    h: HeaderMap,
    Json(edit): Json<Edit>,
) -> Result<Response> {
    origin(&h, &s.origin)?;
    owner(&s, &h, async |tx, a, cl| {
        let Some(id) = edit.id.as_deref() else {
            let id = message("body.id", "string");
            return Ok(invalid(if edit.update.is_none() {
                format!("{id}; {}", message("body.update", "object"))
            } else {
                id
            }));
        };
        let Some(update) = edit.update else {
            return Ok(required("body.update", "object"));
        };
        if id.is_empty() {
            return Ok(missing(""));
        }
        let Some(current) = records(tx, a, cl, Some(id)).await?.pop() else {
            return Ok(missing(id));
        };
        let scopes = update.scopes;
        if scopes.iter().any(|v| v != &cl.scope) {
            // The provisioned public client has no owner or reference ID.
            let error = json!({"error":"invalid_request",
                "error_description":"unable to provide scopes to null"});
            return Ok((StatusCode::BAD_REQUEST, Json(error)).into_response());
        }
        // A removed grant cannot be reactivated by restoring a scope.
        // A fresh approval creates a new grant and authorization code.
        if !scopes.is_empty() && current["scopes"] != json!(scopes) {
            return Err(Denied);
        }
        let mut q = Query::update();
        q.table("oauthConsent")
            .value("scopes", json!(scopes).to_string())
            .value("updatedAt", now_millis() / 1000 * 1000)
            .and_where(Expr::col("id").eq(id))
            .and_where(Expr::col("userId").eq(a.user.as_str()))
            .and_where(Expr::col("clientId").eq(cl.id.as_str()))
            .and_where(Expr::col("referenceId").eq(a.organization.as_str()))
            .and_where(Expr::col("resources").eq(provision::list(&cl.resource)))
            .and_where(Expr::col("scopes").eq(current["scopes"].to_string()));
        write(tx, &q).await?;
        Ok(Json(records(tx, a, cl, Some(id)).await?.pop().ok_or(Denied)?).into_response())
    })
    .await
}

pub(in crate::provider::self_service) async fn delete(
    State(s): State<Arc<Server>>,
    h: HeaderMap,
    Json(k): Json<Key>,
) -> Result<Response> {
    origin(&h, &s.origin)?;
    owner(&s, &h, async |tx, a, cl| {
        let Some(id) = k.id else {
            return Ok(required("body.id", "string"));
        };
        if id.is_empty() {
            return Ok(missing(""));
        }
        let mut q = Query::delete();
        q.from_table("oauthConsent")
            .and_where(Expr::col("id").eq(id.as_str()))
            .and_where(Expr::col("userId").eq(a.user.as_str()))
            .and_where(Expr::col("clientId").eq(cl.id.as_str()))
            .and_where(Expr::col("referenceId").eq(a.organization.as_str()))
            .and_where(Expr::col("resources").eq(provision::list(&cl.resource)));
        Ok(match db::count(tx, &q).await? {
            0 => missing(&id),
            1 => StatusCode::OK.into_response(),
            _ => return Err(Denied),
        })
    })
    .await
}
