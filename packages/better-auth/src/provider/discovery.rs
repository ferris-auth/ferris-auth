use super::*;
pub async fn jwks(State(s): State<Arc<Server>>) -> Result<Json<Value>> {
    s.live_key(&s.connection()?).await?;
    Ok(Json(json!({"keys":[s.key.jwk]})))
}
pub async fn issuer(State(s): State<Arc<Server>>) -> Result<Json<Value>> {
    let base = &s.issuer;
    let mut v = json!({"issuer":base,
        "authorization_endpoint":format!("{base}/oauth2/authorize"),
        "token_endpoint":format!("{base}/oauth2/token"),
        "jwks_uri":format!("{base}/jwks"),
        "response_types_supported":["code"],
        "grant_types_supported":["authorization_code"],
        "code_challenge_methods_supported":["S256"],
        "token_endpoint_auth_methods_supported":["none"],
        "authorization_response_iss_parameter_supported":true,
        "scopes_supported":[s.client()?.scope]});
    if s.revoke_jwt {
        v["revocation_endpoint"] = json!(format!("{base}/oauth2/revoke"));
        v["revocation_endpoint_auth_methods_supported"] = json!(["none"]);
    }
    Ok(Json(v))
}
pub async fn resource(State(s): State<Arc<Server>>) -> Result<Json<Value>> {
    let cl = s.client()?;
    Ok(Json(
        json!({"resource":cl.resource,"authorization_servers":[s.issuer],
        "scopes_supported":[cl.scope],"bearer_methods_supported":["header"]}),
    ))
}
