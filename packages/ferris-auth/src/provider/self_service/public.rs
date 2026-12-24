use super::*;

#[derive(Deserialize)]
pub(super) struct Lookup {
    client_id: String,
}

// Only the consent-screen allowlist. In particular never return registered
// redirect URIs, the owner's identity, custom metadata or key material.
pub(super) async fn lookup(
    State(s): State<Arc<Server>>,
    h: HeaderMap,
    Params(query): Params<Lookup>,
) -> Result<Response> {
    owner(&s, &h, async |tx, _, cl| {
        if query.client_id != cl.id {
            return Ok(absent("client not found"));
        }
        let mut q = Query::select();
        q.columns(["name", "uri", "icon", "tos", "policy", "contacts"])
            .from("oauthClient")
            .and_where(Expr::col("clientId").eq(cl.id.as_str()))
            .and_where(Expr::col("disabled").eq(false));
        let row = one(tx, &q).await?;
        let mut output = json!({"client_id":cl.id,"redirect_uris":[]});
        for (i, name) in [
            "client_name",
            "client_uri",
            "logo_uri",
            "tos_uri",
            "policy_uri",
        ]
        .iter()
        .enumerate()
        {
            if let Some(v) = row.get::<Option<String>>(i as i32)? {
                output[*name] = json!(v);
            }
        }
        if let Some(raw) = row.get::<Option<String>>(5)? {
            output["contacts"] =
                json!(serde_json::from_str::<Vec<String>>(&raw).map_err(|_| Denied)?);
        }
        Ok(Json(output).into_response())
    })
    .await
}
