use super::*;
use crate::adapters::Operation::{Admin, System};
use crate::auth::{credentials, now_millis, sign_in::admit};
use auth_core::storage::{admin::Op, system};
use axum::http::HeaderMap;
use zeroize::Zeroizing;

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Input {
    user_id: String,
    new_password: String,
}

fn forbidden() -> Response {
    error(
        S::FORBIDDEN,
        "YOU_ARE_NOT_ALLOWED_TO_SET_USERS_PASSWORD",
        "You are not allowed to set users password",
    )
}

pub(super) async fn handle(
    State(a): State<Arc<Auth>>,
    h: HeaderMap,
    Json(input): Json<Input>,
) -> AuthResult<Response> {
    let value = Zeroizing::new(input.new_password);
    let id = input.user_id;
    let actor = session::session_for_headers(&a, &h)
        .await?
        .ok_or_else(crate::auth::identity::denied)?;
    if actor.user.role != "superadmin" || id == actor.user.id {
        return Ok(forbidden());
    }
    if !credentials::valid_password(&value) {
        return Ok(if value.chars().count() < 15 {
            error(S::BAD_REQUEST, "PASSWORD_TOO_SHORT", "Password too short")
        } else {
            error(S::BAD_REQUEST, "PASSWORD_TOO_LONG", "Password too long")
        });
    }
    let permit = admit(&a)?;
    let (hash, mut permit) =
        tokio::task::spawn_blocking(move || (credentials::hash_password(&value), permit))
            .await
            .map_err(unavailable)?;
    let hash = Zeroizing::new(hash.map_err(unavailable)?);
    let db = a.database.connect().map_err(unavailable)?;
    let tx = db
        .transaction_with_behavior(libsql::TransactionBehavior::Immediate)
        .await
        .map_err(unavailable)?;
    let reply = async {
        let fresh = session::lookup_on(&tx, &h, &a)
            .await?
            .ok_or_else(crate::auth::identity::denied)?;
        if fresh.user.role != "superadmin"
            || fresh.session.id != actor.session.id
            || fresh.user.id != actor.user.id
        {
            return Ok(forbidden());
        }
        let Some(target) = profile::find(&a, &tx, &id).await? else {
            return Ok(profile::missing());
        };
        if !matches!(target["role"].as_str(), Some("user" | "admin")) {
            return Ok(forbidden());
        }
        let now = now_millis();
        let key = uuid::Uuid::now_v7().to_string();
        let operation = if a
            .adapter
            .credential(&tx, &id)
            .await
            .map_err(unavailable)?
            .is_some()
        {
            Admin(Op::Password(&id, &hash, now))
        } else {
            System(system::Op::Credential {
                id: &key,
                user: &id,
                hash: &hash,
                now,
            })
        };
        if a.adapter.execute(&tx, operation).await.map_err(unavailable)? != 1 {
            return Ok(profile::missing());
        }
        a.adapter
            .execute(&tx, Admin(Op::RevokeUser(&id)))
            .await
            .map_err(unavailable)?;
        let sessions = Admin(Op::Sessions(&id, a.plugins.teams()));
        let mut rows = a.adapter.query(&tx, sessions).await.map_err(unavailable)?;
        if rows.next().await.map_err(unavailable)?.is_some() {
            return Err(unavailable("session"));
        }
        Ok(Json(json!({"status":true})).into_response())
    }
    .await;
    if reply.as_ref().is_ok_and(|r| r.status().is_success()) {
        tx.commit().await.map_err(unavailable)?;
        permit.1 = 0;
    } else {
        tx.rollback().await.map_err(unavailable)?;
    }
    reply
}
