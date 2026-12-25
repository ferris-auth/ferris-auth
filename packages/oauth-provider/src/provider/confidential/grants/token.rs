use super::*;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    grant_type: String,
    client_id: Option<String>,
    client_secret: Option<String>,
    resource: String,
    scope: Option<String>,
}

pub async fn token(s: &Server, h: &HeaderMap, b: &[u8]) -> Result<Response> {
    let r: Input = form(h, b)?;
    ensure(r.grant_type == "client_credentials")?;
    let Some((client_id, secret)) =
        posted_credentials(r.client_id.as_deref(), r.client_secret.as_deref())
    else {
        return Ok(invalid_posted_client());
    };
    let c = s.connection()?;
    db::run(&c, async |tx| {
        let Ok(org) = owner(s, tx, client_id, Some(secret)).await else {
            return Ok(invalid_posted_client());
        };
        let Some(g) = s
            .grants
            .iter()
            .find(|g| g.client == client_id && g.organization == org && g.resource == r.resource)
        else {
            return Ok((
                StatusCode::BAD_REQUEST,
                Json(json!({"error":"invalid_target"})),
            )
                .into_response());
        };
        let scopes = r
            .scope
            .map(|v| v.split(' ').map(str::to_owned).collect())
            .unwrap_or_else(|| g.scopes.clone());
        if scopes.len() > 16
            || scopes
                .iter()
                .enumerate()
                .any(|(i, x)| !g.scopes.contains(x) || scopes[..i].contains(x))
        {
            return Ok((
                StatusCode::BAD_REQUEST,
                Json(json!({"error":"invalid_scope"})),
            )
                .into_response());
        }
        let binding = g.current(s, tx, &scopes).await?;
        let t = now_millis() / 1000;
        let expires = t + 300;
        let key = id();
        let scope = scopes.join(" ");
        let v = json!({"sub":g.client,"azp":g.client,"client_id":g.client,"scope":scope,
            "iat":t,"exp":expires,"iss":s.issuer,"aud":g.resource,"jti":key,"binding":binding});
        let raw = s.key.issue("at+jwt", &v).ok_or(Denied)?;
        ensure(raw.len() <= 4096)?;
        let mut q = Query::insert();
        q.into_table("oauthAccessToken")
            .columns([
                "id",
                "token",
                "clientId",
                "referenceId",
                "resources",
                "scopes",
                "createdAt",
                "expiresAt",
            ])
            .values_panic([
                key.into(),
                digest(&raw).into(),
                g.client.clone().into(),
                org.into(),
                provision::list(&g.resource).into(),
                json!(scopes).to_string().into(),
                (t * 1000).into(),
                (expires * 1000).into(),
            ]);
        write(tx, &q).await?;
        Ok(Json(
            json!({"access_token":raw,"token_type":"Bearer","expires_in":300,
                "expires_at":expires,"scope":scope}),
        )
        .into_response())
    })
    .await
}
