use super::*;
pub(in crate::provider) fn routes(r: Router<Arc<Server>>) -> Router<Arc<Server>> {
    r.route("/api/auth/oauth2/public-client-prelogin", post(prelogin))
        .route("/api/auth/oauth2/continue", post(resume))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Prelogin {
    client_id: String,
    oauth_query: String,
}
async fn prelogin(State(s): State<Arc<Server>>, Json(p): Json<Prelogin>) -> Result<Response> {
    let req = signed::validate(&s, &p.oauth_query)?;
    if req.client_id != p.client_id {
        return Ok((
            StatusCode::UNAUTHORIZED,
            Json(json!({"error":"invalid_client",
            "error_description":"client_id does not match the signed oauth_query"})),
        )
            .into_response());
    }
    let db = s.connection()?;
    db::run(&db, async |tx| {
        s.binding(tx).await?;
        public::display(tx, s.client()?).await
    })
    .await
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Continue {
    oauth_query: String,
    selected: Option<bool>,
    created: Option<bool>,
    #[serde(rename = "postLogin")]
    post_login: Option<bool>,
}
async fn resume(
    State(s): State<Arc<Server>>,
    h: HeaderMap,
    Json(p): Json<Continue>,
) -> Result<Response> {
    origin(&h, &s.origin)?;
    let req = signed::validate(&s, &p.oauth_query)?;
    ensure([p.selected, p.created, p.post_login].contains(&Some(true)))?;
    owner(&s, &h, async |_, _, _| {
        let query = serde_urlencoded::to_string(req).map_err(|_| Denied)?;
        // Redirect only to our own consent flow. The browser must still approve.
        Ok(
            Json(json!({"redirect":true,"url":format!("{}/oauth2/authorize?{query}",s.issuer)}))
                .into_response(),
        )
    })
    .await
}
