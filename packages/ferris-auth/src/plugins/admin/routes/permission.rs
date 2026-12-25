use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdminReadAction {
    List,
    Get,
}

/// Optional standalone router extension granting only user-list and user-read
/// permissions to an authenticated role. Install using axum::Extension.
#[derive(Clone, Copy)]
pub struct AdminReadPolicy(pub fn(&str, AdminReadAction) -> bool);

/// Optional standalone authority to ban and unban ordinary users.
/// Only trusted applications may install this extension.
#[derive(Clone, Copy)]
pub struct AdminBanPolicy(pub fn(&str) -> bool);

pub(super) fn allows_ban(auth: &Auth, role: &str, policy: Option<&AdminBanPolicy>) -> bool {
    auth.managed.is_none() && policy.is_some_and(|rule| (rule.0)(role))
}

pub(super) fn allows(
    auth: &Auth,
    role: &str,
    action: AdminReadAction,
    policy: Option<&AdminReadPolicy>,
) -> bool {
    role == "superadmin"
        || (auth.managed.is_none() && policy.is_some_and(|rule| (rule.0)(role, action)))
}

// Check the actor from the database, never a role or userId supplied by the browser.
// Only advertise permissions with a registered operation in this strict profile.
pub(super) fn check(
    auth: &Auth,
    role: &str,
    input: Value,
    policy: Option<&AdminReadPolicy>,
    delegated_ban: bool,
) -> Response {
    let invalid = || error(S::BAD_REQUEST, "VALIDATION_ERROR", "Invalid request");
    let Some(resources) = input["permissions"].as_object() else {
        return invalid();
    };
    if resources.is_empty() || input.get("permission").is_some() {
        return invalid();
    }
    let mut success = true;
    for (domain, verbs) in resources {
        let Some(verbs) = verbs.as_array().filter(|a| !a.is_empty()) else {
            return invalid();
        };
        for verb in verbs {
            let Some(verb) = verb.as_str() else {
                return invalid();
            };
            let read = match (domain.as_str(), verb) {
                ("user", "list") => Some(AdminReadAction::List),
                ("user", "get") => Some(AdminReadAction::Get),
                _ => None,
            };
            if let Some(action) = read {
                success &= allows(auth, role, action, policy);
                continue;
            }
            if domain == "user" && verb == "ban" {
                success &= role == "superadmin" || delegated_ban;
                continue;
            }
            success &= role == "superadmin"
                && matches!(
                    (domain.as_str(), verb),
                    (
                        "user",
                        "delete"
                            | "impersonate"
                            | "create"
                            | "update"
                            | "set-role"
                            | "set-password"
                    ) | ("session", "list" | "revoke")
                );
        }
    }
    Json(json!({"success":success,"error":null})).into_response()
}
