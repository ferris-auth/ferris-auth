use super::*;
pub async fn jwks(State(s): State<Arc<Server>>) -> Result<Json<Value>> {
    s.live_key(&s.connection()?).await?;
    Ok(Json(json!({"keys":[s.key.jwk]})))
}
pub async fn issuer(State(s): State<Arc<Server>>) -> Result<Json<Value>> {
    Ok(Json(s.oauth_server_config().ok_or(Denied)?))
}
impl Service {
    /// Metadata for the enabled authorization-code profile. Do not advertise
    /// registration, grants or key algorithms that are unavailable here.
    pub fn oauth_server_config(&self) -> Option<Value> {
        let s = self;
        let base = &s.issuer;
        let mut v = json!({"issuer":base,
        "authorization_endpoint":format!("{base}/oauth2/authorize"),
        "token_endpoint":format!("{base}/oauth2/token"),
        "jwks_uri":format!("{base}/jwks"),
        "response_types_supported":["code"],
        "response_modes_supported":["query"],
        "backchannel_logout_supported":false,
        "backchannel_logout_session_supported":false,
        "grant_types_supported":["authorization_code"],
        "code_challenge_methods_supported":["S256"],
        "token_endpoint_auth_methods_supported":["none"],
        "authorization_response_iss_parameter_supported":true,
        "scopes_supported":[s.client.as_ref()?.scope]});
        if !s.grants.is_empty() {
            v["grant_types_supported"] = json!(["authorization_code", "client_credentials"]);
            v["token_endpoint_auth_methods_supported"] = json!(["none", "client_secret_post"]);
            for scope in s.grants.iter().flat_map(|g| &g.scopes) {
                let all = v["scopes_supported"].as_array_mut()?;
                if !all.contains(&json!(scope)) {
                    all.push(json!(scope));
                }
            }
        }
        if s.private.is_some() {
            v["introspection_endpoint"] = json!(format!("{base}/oauth2/introspect"));
            v["introspection_endpoint_auth_methods_supported"] = json!(["client_secret_post"]);
        }
        if s.dynamic && s.clients.is_some() {
            v["registration_endpoint"] = json!(format!("{base}/oauth2/register"));
        }
        if s.revoke_jwt {
            v["revocation_endpoint"] = json!(format!("{base}/oauth2/revoke"));
            v["revocation_endpoint_auth_methods_supported"] = json!(["none"]);
        }
        Some(v)
    }
}
pub async fn resource(State(s): State<Arc<Server>>) -> Result<Json<Value>> {
    let cl = s.client()?;
    Ok(Json(
        json!({"resource":cl.resource,"authorization_servers":[s.issuer],
        "scopes_supported":[cl.scope],"bearer_methods_supported":["header"]}),
    ))
}
