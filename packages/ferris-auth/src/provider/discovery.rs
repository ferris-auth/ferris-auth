use super::*;
pub async fn jwks(State(s): State<Arc<Server>>) -> Result<Json<Value>> {
    s.live_key(&s.connection()?).await?;
    Ok(Json(json!({"keys":[s.key.jwk]})))
}
pub async fn resource(State(s): State<Arc<Server>>) -> Result<Json<Value>> {
    let cl = s.registered().ok_or(Denied)?;
    Ok(Json(
        json!({"resource":cl.resource,"authorization_servers":[s.issuer],
        "scopes_supported":[cl.scope],"bearer_methods_supported":["header"]}),
    ))
}
