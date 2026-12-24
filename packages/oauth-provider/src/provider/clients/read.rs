use super::*;
pub(super) async fn all(tx: &Connection, org: &str, key: Option<&str>) -> Result<Vec<Value>> {
    let mut q = Query::select();
    q.columns([
        "clientId",
        "createdAt",
        "redirectUris",
        "scopes",
        "disabled",
    ])
    .columns(metadata::COLS)
    .from("oauthClient")
    .and_where(Expr::col("referenceId").eq(org))
    .and_where(Expr::col("userId").is_null())
    .and_where(Expr::col("clientSecret").is_null())
    .and_where(Expr::col("tokenEndpointAuthMethod").eq("none"))
    .and_where(Expr::col("requirePKCE").eq(true))
    .and_where(Expr::col("skipConsent").eq(false))
    .and_where(Expr::col("grantTypes").eq(provision::list("authorization_code")))
    .and_where(Expr::col("responseTypes").eq(provision::list("code")));
    if let Some(k) = key {
        q.and_where(Expr::col("clientId").eq(k));
    }
    let mut rows = db::read(tx, &q).await?;
    let mut items = vec![];
    while let Some(r) = rows.next().await? {
        let array = |s: String| serde_json::from_str::<Vec<String>>(&s).map_err(|_| Denied);
        let mut v = json!({
            "client_id":r.get::<String>(0)?,
            "client_id_issued_at":r.get::<i64>(1)?/1000,
            "redirect_uris":array(r.get(2)?)?,
            "scope":array(r.get(3)?)?.join(" "),
            "disabled":r.get::<i64>(4)?==1,
            "reference_id":org,
            "token_endpoint_auth_method":"none","require_pkce":true,"skip_consent":false,
            "grant_types":["authorization_code"],"response_types":["code"]
        });
        for (i, k) in metadata::NAMES.iter().enumerate() {
            if let Some(s) = r.get::<Option<String>>(5 + i as i32)? {
                v[*k] = if *k == "contacts" {
                    json!(array(s)?)
                } else {
                    json!(s)
                };
            }
        }
        items.push(v);
    }
    Ok(items)
}
