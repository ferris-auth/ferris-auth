use super::*;

// Static default roles. Every protected route checks authority separately.
pub(super) fn check(a: &Actor, b: &Value, teams: bool) -> Result<Value> {
    let invalid = || err(400, "VALIDATION_ERROR");
    let map = b["permissions"]
        .as_object()
        .filter(|v| !v.is_empty())
        .ok_or_else(invalid)?;
    if b.get("permission").is_some() {
        return Err(invalid());
    }
    let admin = matches!(a.role.as_str(), "owner" | "admin");
    let mut allowed = true;
    for (domain, actions) in map {
        for v in actions.as_array().filter(|v| !v.is_empty()).ok_or_else(invalid)? {
            let action = v.as_str().ok_or_else(invalid)?;
            allowed &= match (domain.as_str(), action) {
                ("organization", "delete") => a.role == "owner",
                ("organization", "update") | ("invitation", "create" | "cancel") => admin,
                ("member" | "ac", "create" | "update" | "delete") => admin,
                ("team", "create" | "update" | "delete") => admin && teams,
                ("ac", "read") => admin || a.role == "member",
                _ => false,
            };
        }
    }
    Ok(json!({"success":allowed,"error":null}))
}
