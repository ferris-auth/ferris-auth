use super::*;
use auth_mcp::{Action, VERSION};
/// Application handler for the active MCP resource. Receives the validated
/// account and parsed request only after the live access check. Applications
/// must authorize individual tools and arguments using the supplied account.
pub type ProtectedHandler =
    for<'a> fn(&'a Connection, &'a Account, auth_mcp::Request) -> ToolResult<'a>;
pub use auth_mcp::Request as McpRequest;
impl Service {
    pub fn protected_handler(mut self, handler: ProtectedHandler) -> io::Result<Self> {
        if self.handler.is_some() || self.tool.is_some() {
            return Err(fail());
        }
        self.handler = Some(handler);
        Ok(self)
    }
}
fn challenge(s: &Server, status: StatusCode) -> Response {
    let failure = if status == StatusCode::FORBIDDEN {
        "insufficient_scope"
    } else {
        "invalid_token"
    };
    let header = format!(
        r#"Bearer resource_metadata="{}/.well-known/oauth-protected-resource/mcp", scope="mcp:read", error="{}""#,
        s.origin, failure
    );
    (
        status,
        [("www-authenticate", header)],
        Json(json!({"jsonrpc":"2.0","id":null,
        "error":{"code":-32000,"message":"Authorization required"}})),
    )
        .into_response()
}

pub async fn handle(
    State(s): State<Arc<Server>>,
    h: HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    if h.contains_key("origin") && origin(&h, &s.origin).is_err() {
        return StatusCode::FORBIDDEN.into_response();
    }
    let unauthorized = || challenge(&s, StatusCode::UNAUTHORIZED);
    let Ok(raw) = bearer(&h) else {
        return unauthorized();
    };
    let Ok(v) = s.verified(raw, true) else {
        return unauthorized();
    };
    if v["scope"] != "mcp:read" {
        return challenge(&s, StatusCode::FORBIDDEN);
    }
    dispatch(&s, raw, v, &h, &body)
        .await
        .unwrap_or_else(|_| unauthorized())
}

async fn dispatch(s: &Server, raw: &str, v: Value, h: &HeaderMap, body: &[u8]) -> Result<Response> {
    let c = s.connection()?;
    db::run(&c, async |tx| {
        let a = access::current(s, tx, raw, &v).await?;

        if !singleton(h, "content-type")
            .is_some_and(|v| v.split(';').next() == Some("application/json"))
        {
            return Ok(StatusCode::UNSUPPORTED_MEDIA_TYPE.into_response());
        }
        let Ok(q) = serde_json::from_slice::<auth_mcp::Request>(body) else {
            return Ok(StatusCode::BAD_REQUEST.into_response());
        };
        if (q.method != "initialize" || h.contains_key("mcp-protocol-version"))
            && singleton(h, "mcp-protocol-version") != Some(VERSION)
        {
            return Ok(StatusCode::BAD_REQUEST.into_response());
        }
        if let Some(handler) = s.handler {
            let result = handler(tx, &a, q).await.ok_or(Denied)?;
            return Ok(Json(result).into_response());
        }
        let t = s.tool.as_ref().ok_or(Denied)?;
        let response = match auth_mcp::dispatch(q, t.name, t.description) {
            Action::Accepted => StatusCode::ACCEPTED.into_response(),
            Action::Reply(v) => Json(v).into_response(),
            Action::Call(id) => {
                let data = (t.run)(tx, &a).await.ok_or(Denied)?;
                Json(auth_mcp::result(id, data)).into_response()
            }
        };
        Ok(response)
    })
    .await
}
