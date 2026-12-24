use super::*;
use auth_core::storage::admin::{Field, Plan};

pub(super) async fn run(auth: &Auth, db: &Connection, actor: &str, id: &str) -> Reply {
    if actor == id {
        return Ok(error(
            S::BAD_REQUEST,
            "YOU_CANNOT_REMOVE_YOURSELF",
            "You cannot remove yourself",
        ));
    }
    let plan = Plan {
        filter: Some((Field::Id, false, id.to_owned())),
        limit: 1,
        ..Default::default()
    };
    let Some(user) = read::fetch(auth.adapter, db, plan, true)
        .await
        .map_err(unavailable)?
    else {
        return Ok(error(S::NOT_FOUND, "USER_NOT_FOUND", "User not found"));
    };
    let denied = || {
        error(
            S::BAD_REQUEST,
            "FAILED_TO_DELETE_USER",
            "Failed to delete user",
        )
    };
    if user["role"] != "user" || user["twoFactorEnabled"] != false {
        return Ok(denied());
    }
    // All changes roll back on a remaining membership or invitation.
    for op in [Admin(Op::RevokeUser(id)), action(Action::Accounts(id))] {
        auth.adapter.execute(db, op).await.map_err(unavailable)?;
    }
    if auth
        .adapter
        .execute(db, action(Action::Delete(id)))
        .await
        .map_err(unavailable)?
        != 1
    {
        return Ok(denied());
    }
    Ok(Json(json!({"success":true})).into_response())
}
