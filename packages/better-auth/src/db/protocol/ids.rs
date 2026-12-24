//! Internal entity keys are UUIDv7. Assertion IDs are protocol data.
use super::super::native::policy::uuid;

pub(super) fn guards(p: &auth_core::Registry) -> String {
    let mut out = String::new();
    for (table, refs) in [
        ("jwks", ""),
        ("oauthClient", "userId"),
        ("oauthResource", ""),
        ("oauthClientResource", ""),
        ("oauthRefreshToken", "userId sessionId"),
        ("oauthAccessToken", "userId sessionId refreshId"),
        ("oauthConsent", "userId"),
    ] {
        if !p.has(if table == "jwks" {
            "jwt"
        } else {
            "oauth-provider"
        }) {
            continue;
        }
        let mut deny = vec![uuid("id")];
        deny.extend(refs.split_whitespace().map(uuid));
        let condition = deny.join(" OR ");
        for event in ["INSERT", "UPDATE"] {
            out.push_str(&format!(
                include_str!("id.sql"), table=table, event=event, condition=condition
            ));
        }
    }
    out
}
