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
impl Service {
    /// Select a same-origin consent page for an authenticated, signed continuation.
    /// The page does not receive a code and still needs explicit user consent.
    pub fn continuation_consent_page(mut self, page: &str) -> io::Result<Self> {
        if self.continuation_page.is_some() || !valid_page(page) {
            return Err(fail());
        }
        self.continuation_page = Some(page.into());
        Ok(self)
    }

    /// Opt in to standalone authorization GET redirects. The host serves
    /// both pages on the issuer origin and approval stays an explicit action.
    pub fn authorization_redirects(mut self, login: &str, consent: &str) -> io::Result<Self> {
        if !valid_page(login) || login == consent {
            return Err(fail());
        }
        self = self.continuation_consent_page(consent)?;
        self.authorization_login_page = Some(login.into());
        Ok(self)
    }
}

fn valid_page(page: &str) -> bool {
    (2..=256).contains(&page.len())
        && page.strip_prefix('/').is_some_and(|path| {
            path.split('/').all(|part| {
                !part.is_empty()
                    && part
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
            })
        })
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
        let url = if let Some(page) = &s.continuation_page {
            // The query was authenticated above. Re-encode the pairs to keep
            // delimiters inside values and preserve repeated ba_param fields.
            let pairs: Vec<(String, String)> =
                serde_urlencoded::from_str(&p.oauth_query).map_err(|_| Denied)?;
            let query = serde_urlencoded::to_string(pairs).map_err(|_| Denied)?;
            format!("{page}?{query}")
        } else {
            let query = serde_urlencoded::to_string(req).map_err(|_| Denied)?;
            format!("{}/oauth2/authorize?{query}", s.issuer)
        };
        Ok(Json(json!({"redirect":true,"url":url})).into_response())
    })
    .await
}
