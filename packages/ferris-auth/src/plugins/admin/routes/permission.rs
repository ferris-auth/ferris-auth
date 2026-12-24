use super::*;

// Check the actor from the database, never a role or userId supplied by the browser.
// Only advertise permissions with a registered operation in this strict profile.
pub(super) fn check(role: &str, input: Value) -> Response {
    let invalid = || error(S::BAD_REQUEST, "VALIDATION_ERROR", "Invalid request");
    let Some(resources) = input["permissions"].as_object() else {
        return invalid();
    };
    if resources.is_empty() || input.get("permission").is_some() {
        return invalid();
    }
    let mut success = role == "superadmin";
    for (domain, verbs) in resources {
        let Some(verbs) = verbs.as_array().filter(|a| !a.is_empty()) else {
            return invalid();
        };
        for verb in verbs {
            let Some(verb) = verb.as_str() else {
                return invalid();
            };
            success &= matches!(
                (domain.as_str(), verb),
                (
                    "user",
                    "delete" | "impersonate" | "create" | "get" | "list" | "update" | "ban" | "set-role" | "set-password"
                ) | ("session", "list" | "revoke")
            );
        }
    }
    Json(json!({"success":success,"error":null})).into_response()
}
