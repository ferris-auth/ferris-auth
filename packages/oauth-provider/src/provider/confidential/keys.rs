use super::*;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Input {
    client_assertion_type: String,
    client_assertion: String,
    jwks: Value,
}

pub(super) async fn endpoint(
    State(s): State<Arc<Server>>,
    h: HeaderMap,
    Json(b): Json<Input>,
) -> Result<Response> {
    machine(&h)?;
    ensure(b.client_assertion_type == "urn:ietf:params:oauth:client-assertion-type:jwt-bearer")?;
    assertion::parse(&b.jwks)?;
    let raw = &b.client_assertion;
    let key = assertion::client(raw)?;
    ensure(key != s.client()?.id)?;
    let policy = s.private.ok_or(Denied)?;
    let c = s.connection()?;
    db::run(&c, async |tx| {
        let mut q = Query::select();
        q.columns(["jwks", "referenceId", "id"])
            .from("oauthClient")
            .and_where(Expr::col("clientId").eq(key.as_str()))
            .and_where(Expr::col("disabled").eq(false))
            .and_where(Expr::col("clientDiscoveryId").is_null())
            .and_where(Expr::col("jwksUri").is_null())
            .and_where(Expr::col("userId").is_null())
            .and_where(Expr::col("clientSecret").is_null())
            .and_where(Expr::col("tokenEndpointAuthMethod").eq("private_key_jwt"));
        let row = one(tx, &q).await?;
        let old = row.get::<String>(0)?;
        let org = row.get::<String>(1)?;
        let id = row.get::<String>(2)?;
        drop(row);
        if org.is_empty() || !policy(ConfidentialAction::RotateKeys, &key, &org) {
            return Ok((
                StatusCode::FORBIDDEN,
                Json(json!({"error":"access_denied"})),
            )
                .into_response());
        }
        let url = format!("{}/oauth2/client/rotate-keys", s.issuer);
        assertion::consume(tx, raw, &key, &old, &url).await?;
        let mut q = Query::update();
        q.table("oauthClient")
            .value("jwks", b.jwks.to_string())
            .value("updatedAt", now_millis())
            .and_where(Expr::col("id").eq(id))
            .and_where(Expr::col("clientId").eq(key.as_str()))
            .and_where(Expr::col("clientDiscoveryId").is_null())
            .and_where(Expr::col("jwksUri").is_null())
            .and_where(Expr::col("userId").is_null())
            .and_where(Expr::col("clientSecret").is_null())
            .and_where(Expr::col("tokenEndpointAuthMethod").eq("private_key_jwt"))
            .and_where(Expr::col("disabled").eq(false))
            .and_where(Expr::col("referenceId").eq(org))
            .and_where(Expr::col("jwks").eq(old));
        write(tx, &q).await?;
        Ok(Json(json!({"client_id":key,"jwks":b.jwks})).into_response())
    })
    .await
}
