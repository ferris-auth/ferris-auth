use super::*;

pub(super) enum Failure {
    Missing,
    NoPayload,
    Rejected,
    Scope,
}

impl Failure {
    pub(super) fn reply(self, s: &Server) -> Response {
        // Only fixed descriptions and the validated server origin enter the header.
        // Never disclose which policy or signature check rejected a credential.
        let metadata = format!(
            r#"resource_metadata="{}/.well-known/oauth-protected-resource/mcp""#,
            s.origin
        );
        let scope = r#"scope="mcp:read""#;
        let basic = format!("{metadata}, {scope}");
        let mut status = StatusCode::UNAUTHORIZED;
        let (params, message) = match self {
            Self::Missing => (basic, "missing authorization header"),
            Self::NoPayload => (
                format!(r#"error="invalid_token", error_description="no token payload", {basic}"#),
                "no token payload",
            ),
            Self::Rejected => (
                format!(r#"error="invalid_token", {basic}"#),
                "Authorization required",
            ),
            Self::Scope => {
                status = StatusCode::FORBIDDEN;
                (
                    format!(r#"error="insufficient_scope", {scope}, {metadata}"#),
                    "Insufficient scope",
                )
            }
        };
        (
            status,
            [
                ("www-authenticate", format!("Bearer {params}")),
                ("access-control-expose-headers", "WWW-Authenticate".into()),
            ],
            Json(json!({"jsonrpc":"2.0","id":null,"error":{"code":-32000,"message":message}})),
        )
            .into_response()
    }
}
