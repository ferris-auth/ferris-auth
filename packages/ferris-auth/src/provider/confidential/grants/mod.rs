use super::*;
mod live;
mod token;
pub use token::token;

/// Exact upper bound for an operator-provisioned machine client. A live
/// client, resource and link are required in addition to this allowlist.
#[derive(Clone)]
pub struct MachineGrant {
    pub client: String,
    pub organization: String,
    pub resource: String,
    pub scopes: Vec<String>,
}
impl Service {
    pub fn machine_grant(mut self, g: MachineGrant) -> io::Result<Self> {
        let cl = self.client.as_ref().ok_or_else(fail)?;
        let reserved = [
            "openid",
            "profile",
            "email",
            "offline_access",
            "phone",
            "address",
            "mcp:read",
        ];
        if g.client == cl.id
            || g.organization.is_empty()
            || g.resource == cl.resource
            || g.resource == format!("{}/mcp", self.origin)
            || g.resource == format!("{}/oauth2/userinfo", self.issuer)
            || self.grants.iter().any(|x| {
                x.client == g.client
                    && (x.resource == g.resource || x.organization != g.organization)
            })
            || g.scopes.is_empty()
            || g.scopes.len() > 16
            || g.scopes.iter().any(|x| {
                reserved.contains(&x.as_str())
                    || Client::new(&g.client, &cl.redirect, &g.resource, x).is_none()
            })
        {
            return Err(fail());
        }
        self.grants.push(g);
        Ok(self)
    }
}

pub async fn inspect(
    s: &Server,
    tx: &Connection,
    raw: &str,
    key: &str,
    org: &str,
) -> Result<Response> {
    let (g, mut v) = s
        .grants
        .iter()
        .filter(|g| g.organization == org)
        .find_map(|g| {
            s.key
                .verify(raw, "at+jwt", &s.issuer, &g.resource)
                .filter(|v| v["client_id"] == g.client)
                .map(|v| (g, v))
        })
        .ok_or(Denied)?;
    ensure(v["sub"] == g.client && v["azp"] == g.client && v.get("sid").is_none())?;
    if key != g.client {
        live::link(tx, key, &g.resource).await?;
    }
    let scopes = claims::text(&v, "scope")?
        .split(' ')
        .map(str::to_owned)
        .collect::<Vec<_>>();
    ensure(v["binding"] == g.current(s, tx, &scopes).await?)?;
    let mut q = Query::select();
    q.column("id")
        .from("oauthAccessToken")
        .and_where(Expr::col("id").eq(claims::text(&v, "jti")?))
        .and_where(Expr::col("token").eq(digest(raw)))
        .and_where(Expr::col("clientId").eq(g.client.as_str()))
        .and_where(Expr::col("referenceId").eq(org))
        .and_where(Expr::col("revoked").is_null())
        .and_where(Expr::col("userId").is_null())
        .and_where(Expr::col("sessionId").is_null())
        .and_where(Expr::col("resources").eq(provision::list(&g.resource)))
        .and_where(Expr::col("scopes").eq(json!(scopes).to_string()))
        .and_where(Expr::col("expiresAt").gt(now_millis()));
    one(tx, &q).await?;
    v.as_object_mut().ok_or(Denied)?.remove("binding");
    v["active"] = json!(true);
    v["token_type"] = json!("Bearer");
    Ok(Json(v).into_response())
}
