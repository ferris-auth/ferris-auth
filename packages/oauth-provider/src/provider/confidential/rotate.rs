use super::*;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Target {
    client_id: String,
}

pub(super) async fn secret(
    State(s): State<Arc<Server>>,
    h: HeaderMap,
    Json(k): Json<Target>,
) -> Result<Response> {
    origin(&h, &s.origin)?;
    let policy = s.private.ok_or(Denied)?;
    let c = s.connection()?;
    db::run(&c, async |tx| {
        let deny = || StatusCode::UNAUTHORIZED.into_response();
        let Ok(a) = s.browser_account(tx, &h).await else {
            return Ok(deny());
        };
        let key = k.client_id.as_str();
        if !policy(ConfidentialAction::RotateSecret(&a), key, &a.organization) {
            return Ok(deny());
        }
        let Ok(org) = owner(&s, tx, key, None).await else {
            return Ok((
                StatusCode::BAD_REQUEST,
                Json(json!({"error":"invalid_client"})),
            )
                .into_response());
        };
        if org != a.organization {
            return Ok(deny());
        }
        let raw = random_token();
        let mut q = Query::update();
        q.table("oauthClient")
            .value("clientSecret", digest(&raw))
            .value("updatedAt", now_millis() / 1000 * 1000)
            .and_where(Expr::col("clientId").eq(key))
            .and_where(Expr::col("disabled").eq(false))
            .and_where(Expr::col("tokenEndpointAuthMethod").eq("client_secret_post"))
            .and_where(Expr::col("userId").is_null())
            .and_where(Expr::col("referenceId").eq(org.as_str()));
        write(tx, &q).await?;
        Ok(Json(
            json!({"client_id":key,"client_secret":raw,"reference_id":org,
            "token_endpoint_auth_method":"client_secret_post"}),
        )
        .into_response())
    })
    .await
}
