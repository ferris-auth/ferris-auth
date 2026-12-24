use super::*;
use policy::BanDefaults;
mod access;
use axum::{
    Extension,
    http::{HeaderMap, Uri},
};
type Reply = AuthResult<Response>;

pub(super) async fn handle(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
    uri: Uri,
    policy: Option<Extension<AdminReadPolicy>>,
    ban_policy: Option<Extension<AdminBanPolicy>>,
    duration: Option<Extension<AdminDefaultBanDuration>>,
    reason: Option<Extension<AdminDefaultBanReason>>,
    Json(data): Json<Value>,
) -> Reply {
    let db = auth.database.connect().map_err(unavailable)?;
    let tx = db
        .transaction_with_behavior(libsql::TransactionBehavior::Immediate)
        .await
        .map_err(unavailable)?;
    let policy = policy.as_ref().map(|p| &p.0);
    let defaults = BanDefaults {
        policy: ban_policy.as_ref().map(|p| &p.0),
        duration: duration.map(|v| v.0).unwrap_or_default(),
        reason: reason
            .as_ref()
            .map(|Extension(AdminDefaultBanReason(text))| text.as_str()),
    };
    let result = perform(&auth, &tx, &headers, uri.path(), data, policy, defaults).await;
    if result.as_ref().is_ok_and(|r| r.status().is_success()) {
        tx.commit().await.map_err(unavailable)?;
    } else {
        tx.rollback().await.map_err(unavailable)?;
    }
    result
}

async fn perform(
    auth: &Auth,
    tx: &Connection,
    headers: &HeaderMap,
    path: &str,
    data: Value,
    policy: Option<&AdminReadPolicy>,
    defaults: BanDefaults<'_>,
) -> Reply {
    let Some(current) = session::lookup_on(tx, headers, auth).await? else {
        return Ok(error(
            S::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Authentication required",
        ));
    };
    if matches!(path, "/admin/remove-user" | "/admin/impersonate-user") {
        return support::begin(auth, tx, headers, current, path, data).await;
    }
    let delegated_ban = !support::present(headers)
        && permission::allows_ban(auth, &current.user.role, defaults.policy);
    if path == "/admin/has-permission" {
        return Ok(permission::check(auth, &current.user.role, data, policy, delegated_ban));
    }
    if path == "/admin/update-user" {
        return profile::update(auth, tx, &current.user, data).await;
    }
    if matches!(
        path,
        "/admin/set-role" | "/admin/ban-user" | "/admin/unban-user"
    ) {
        return policy::update(auth, tx, &current.user, path, data, defaults, delegated_ban).await;
    }
    access::perform(auth, tx, &current.user.role, path, data).await
}
