mod confirmation;
mod logout;
use super::*;

impl Service {
    /// Explicit single-scope OpenID Connect profile. Does not share the MCP
    /// resource or audience. No email, phone or profile claims are released.
    pub fn openid_client(
        self,
        id: &str,
        redirect: &str,
        permit: fn(&Account) -> bool,
    ) -> io::Result<Self> {
        let userinfo = format!("{}/oauth2/userinfo", self.issuer);
        let mut s = self.client(id, redirect, &userinfo, "openid", permit)?;
        s.oidc = true;
        Ok(s)
    }

    pub fn openid_config(&self) -> Option<Value> {
        if !self.oidc {
            return None;
        }
        let mut doc = self.oauth_server_config()?;
        let extra = json!({
            "userinfo_endpoint":format!("{}/oauth2/userinfo",self.issuer),
            "end_session_endpoint":format!("{}/oauth2/end-session",self.issuer),
            "id_token_signing_alg_values_supported":["EdDSA"],
            "subject_types_supported":["public"],
            "claims_supported":["iss","aud","iat","exp","sub","sid","nonce","jti"],
            "claims_parameter_supported":false,
            "request_parameter_supported":false,
            "request_uri_parameter_supported":false,
            "prompt_values_supported":["consent"]
        });
        doc.as_object_mut()?.extend(extra.as_object()?.clone());
        Some(doc)
    }
}

pub(super) fn routes(r: Router<Arc<Server>>) -> Router<Arc<Server>> {
    r.route("/api/auth/.well-known/openid-configuration", get(discover))
        .route("/api/auth/oauth2/userinfo", get(info).post(info))
        .route(
            "/api/auth/oauth2/end-session",
            get(logout::start).post(logout::submit),
        )
        .route(
            "/api/auth/oauth2/end-session/confirm",
            post(logout::confirm),
        )
}

async fn discover(State(s): State<Arc<Server>>) -> Result<Json<Value>> {
    Ok(Json(s.openid_config().ok_or(Denied)?))
}
pub(super) fn identity(s: &Server, a: &Account, nonce: Option<&str>, now: i64) -> Result<String> {
    let mut v = json!({"iss":s.issuer,"aud":s.client()?.id,"iat":now,"exp":now+300,
        "jti":id(),"sid":a.session,"sub":a.user});
    if let Some(n) = nonce {
        v["nonce"] = json!(n);
    }
    s.key.issue("JWT", &v).ok_or(Denied)
}

async fn info(State(s): State<Arc<Server>>, h: HeaderMap) -> Response {
    let check = async {
        let raw = bearer(&h)?;
        let v = s.verified(raw, true)?;
        ensure(v["scope"] == "openid")?;
        let c = s.connection()?;
        db::run(&c, async |tx| {
            let a = access::current(&s, tx, raw, &v).await?;
            Ok(Json(json!({"sub":a.user})).into_response())
        })
        .await
    };
    check.await.unwrap_or_else(|_| {
        (
            StatusCode::UNAUTHORIZED,
            [("www-authenticate", "Bearer error=\"invalid_token\"")],
            Json(json!({"error":"invalid_token"})),
        )
            .into_response()
    })
}
