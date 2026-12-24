use super::*;
use axum::body::Bytes;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RequestBody {
    client_id: Option<String>,
    client_secret: Option<String>,
    token: Option<String>,
    token_type_hint: Option<String>,
}

pub(super) async fn endpoint(
    State(s): State<Arc<Server>>,
    h: HeaderMap,
    b: Bytes,
) -> Result<Response> {
    machine(&h)?;
    let r: RequestBody = form(&h, &b)?;
    let policy = s.private.ok_or(Denied)?;
    let Some((key, password)) =
        posted_credentials(r.client_id.as_deref(), r.client_secret.as_deref())
    else {
        return Ok((
            StatusCode::UNAUTHORIZED,
            [("www-authenticate", r#"Basic realm="oauth""#)],
            Json(json!({"error":"invalid_client",
                "error_description":"missing required credentials"})),
        )
            .into_response());
    };
    let c = s.connection()?;
    db::run(&c, async |tx| {
        let Ok(org) = owner(&s, tx, key, Some(password)).await else {
            return Ok(invalid_posted_client());
        };
        if !policy(ConfidentialAction::Introspect, key, &org) {
            return Ok(invalid_posted_client());
        }
        let raw = r.token.as_deref().ok_or(Denied)?;
        let raw = raw.strip_prefix("Bearer ").unwrap_or(raw);
        ensure(!raw.is_empty())?;
        let inactive = || Json(json!({"active":false})).into_response();
        if r.token_type_hint.as_deref() == Some("refresh_token") {
            return Ok(inactive());
        }
        let Ok(v) = s.verify_access(raw) else {
            if !s.grants.is_empty() {
                return Ok(grants::inspect(&s, tx, raw, key, &org)
                    .await
                    .unwrap_or_else(|_| inactive()));
            }
            return Ok(inactive());
        };
        let mut q = Query::select();
        q.column("id")
            .from("oauthClientResource")
            .and_where(Expr::col("clientId").eq(key))
            .and_where(Expr::col("resourceId").eq(s.client()?.resource.as_str()));
        if one(tx, &q).await.is_err() {
            return Ok(inactive());
        }
        let Ok(a) = access::current(&s, tx, raw, &v).await else {
            return Ok(inactive());
        };
        if a.organization != org {
            return Ok(inactive());
        }
        let mut out = json!({"active":true,"token_type":"Bearer"});
        for name in [
            "iss",
            "aud",
            "sub",
            "client_id",
            "scope",
            "iat",
            "exp",
            "jti",
        ] {
            out[name] = v[name].clone();
        }
        Ok(Json(out).into_response())
    })
    .await
}
