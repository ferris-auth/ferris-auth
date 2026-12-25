use super::*;
use axum::body::Bytes;
use provision::list;
use tickets::Grant;

pub async fn token(State(s): State<Arc<Server>>, h: HeaderMap, b: Bytes) -> Result<Response> {
    machine(&h)?;
    #[derive(Deserialize)]
    struct GrantType {
        grant_type: String,
    }
    let grant: GrantType = form(&h, &b)?;
    if grant.grant_type == "client_credentials" && !s.grants.is_empty() {
        return confidential::grants::token(&s, &h, &b).await;
    }
    if grant.grant_type != "authorization_code" {
        return Ok((
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"unsupported_grant_type",
                "error_description":"grant type is unavailable for this profile"})),
        )
            .into_response());
    }
    let t: Token = form(&h, &b)?;
    Ok(match issue(&s, t).await {
        Ok(body) => Json(body).into_response(),
        Err(_) => (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"invalid_grant","error_description":"invalid code"})),
        )
            .into_response(),
    })
}

async fn issue(s: &Server, t: Token) -> Result<Value> {
    let c = s.connection()?;
    db::run(&c, async |tx| {
        let grant = Grant::take(tx, "code", &t.code).await?;
        let cl = s.client()?;
        let account = s.session_account(tx, &grant.session).await?;
        grant.validate(s, tx, &account).await?;
        approve::valid(tx, cl, &account, &grant.id).await?;
        ensure(grant.request.exchange(&t))?;
        let now = now_millis() / 1000;
        let key = id();
        let raw = s.sign(&account, &key, &grant.binding, now)?;
        let mut data = json!({"access_token":raw,"token_type":"Bearer",
            "expires_in":300,"expires_at":now+300,"scope":cl.scope});
        if s.oidc {
            data["id_token"] = json!(oidc::identity(
                s,
                &account,
                grant.request.nonce.as_deref(),
                now
            )?);
        }
        let mut q = Query::insert();
        q.into_table("oauthAccessToken")
            .columns([
                "id",
                "token",
                "clientId",
                "sessionId",
                "userId",
                "referenceId",
                "authorizationCodeId",
                "resources",
                "expiresAt",
                "createdAt",
                "scopes",
            ])
            .values_panic([
                key.into(),
                digest(&raw).into(),
                cl.id.clone().into(),
                account.session.into(),
                account.user.into(),
                account.organization.into(),
                grant.id.into(),
                list(&cl.resource).into(),
                ((now + 300) * 1000).into(),
                (now * 1000).into(),
                list(&cl.scope).into(),
            ]);
        write(tx, &q).await?;
        Ok(data)
    })
    .await
}
