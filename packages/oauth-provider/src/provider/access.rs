use super::*;
use axum::body::Bytes;
use claims::text;
use provision::list;

pub async fn current(s: &Server, c: &Connection, raw: &str, v: &Value) -> Result<Account> {
    let cl = s.client()?;
    ensure(v["azp"] == cl.id && v["client_id"] == cl.id && v["scope"] == cl.scope)?;
    let a = s.session_account(c, text(v, "sid")?).await?;
    s.approved(&a)?;
    ensure(v["sub"] == a.user && v["binding"] == tickets::binding(&a, &s.binding(c).await?))?;
    if let Some(name) = &s.org_claim {
        ensure(v[name] == a.organization)?
    }
    let mut q = Query::select();
    q.column("authorizationCodeId")
        .from("oauthAccessToken")
        .and_where(Expr::col("token").eq(digest(raw)))
        .and_where(Expr::col("id").eq(text(v, "jti")?))
        .and_where(Expr::col("clientId").eq(cl.id.as_str()))
        .and_where(Expr::col("sessionId").eq(a.session.as_str()))
        .and_where(Expr::col("userId").eq(a.user.as_str()))
        .and_where(Expr::col("referenceId").eq(a.organization.as_str()))
        .and_where(Expr::col("expiresAt").gt(now_millis()))
        .and_where(Expr::col("revoked").is_null())
        .and_where(Expr::col("scopes").eq(list(&cl.scope)))
        .and_where(Expr::col("resources").eq(list(&cl.resource)));
    let grant = one(c, &q).await?.get::<String>(0)?;
    approve::valid(c, cl, &a, &grant).await?;
    Ok(a)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Revoke {
    token: String,
    client_id: String,
    token_type_hint: Option<String>,
}

pub async fn revoke(State(s): State<Arc<Server>>, h: HeaderMap, b: Bytes) -> Result<Response> {
    machine(&h)?;
    let r: Revoke = form(&h, &b)?;
    ensure(s.client()?.id == r.client_id && !r.token.is_empty())?;
    if !s.revoke_jwt || r.token_type_hint.is_some_and(|x| x != "access_token") {
        let description = if s.revoke_jwt {
            "only access_token can be revoked by this profile"
        } else {
            "JWT access tokens are self-contained and cannot be revoked server-side"
        };
        return Ok((
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"unsupported_token_type","error_description":description})),
        )
            .into_response());
    }
    let c = s.connection()?;
    db::run(&c, async |tx| {
        let client = r.client_id.as_str();
        let token = digest(&r.token);
        let mut owned = Query::select();
        owned
            .column("authorizationCodeId")
            .from("oauthAccessToken")
            .and_where(Expr::col("clientId").eq(client))
            .and_where(Expr::col("token").eq(token.as_str()));
        let mut drop_consent = Query::delete();
        drop_consent
            .from_table("oauthConsent")
            .and_where(Expr::col("clientId").eq(client))
            .and_where(Expr::col("id").in_subquery(owned));
        db::count(tx, &drop_consent).await?;
        let mut q = Query::update();
        q.table("oauthAccessToken")
            .value("revoked", now_millis())
            .and_where(Expr::col("clientId").eq(client))
            .and_where(Expr::col("token").eq(token))
            .and_where(Expr::col("revoked").is_null());
        db::count(tx, &q).await?;
        Ok(StatusCode::OK.into_response())
    })
    .await
}
