use super::*;
use crate::adapters::Operation::{Admin, System};
use auth_core::storage::{
    admin::{Field, NewUser, Op, Plan},
    system,
};
use uuid::Uuid;

/// Standalone default for admin provisioning, installed with `axum::Extension`.
/// Explicit user roles take precedence. Provisioning still requires a superadmin.
#[derive(Clone, Copy, Debug, Default)]
pub enum AdminDefaultRole {
    #[default]
    User,
    Admin,
}

impl AdminDefaultRole {
    fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Admin => "admin",
        }
    }
}

pub(super) async fn write(
    a: &Auth,
    tx: &Connection,
    i: Input,
    hash: Option<Zeroizing<String>>,
    default_role: Option<AdminDefaultRole>,
) -> AuthResult<Response> {
    for (field, value) in [
        (Field::Email, Some(&i.email)),
        (Field::Username, i.data.username.as_ref()),
    ] {
        let Some(text) = value else {
            continue;
        };
        let query = Plan {
            filter: Some((field, false, text.clone())),
            limit: 1,
            ..Plan::default()
        };
        if read::fetch(a.adapter, tx, query, true)
            .await
            .map_err(unavailable)?
            .is_some()
        {
            return Ok(match field {
                Field::Username => error(
                    S::BAD_REQUEST,
                    "USERNAME_IS_ALREADY_TAKEN",
                    "Username is already taken. Please try another.",
                ),
                _ => error(
                    S::BAD_REQUEST,
                    "USER_ALREADY_EXISTS_USE_ANOTHER_EMAIL",
                    "User already exists. Use another email.",
                ),
            });
        }
    }
    let id = Uuid::now_v7().to_string();
    let now = crate::auth::now_millis();
    let default = default_role
        .filter(|_| a.managed.is_none())
        .unwrap_or_default();
    let record = NewUser {
        id: &id,
        name: &i.name,
        email: &i.email,
        role: i.role.as_deref().unwrap_or(default.as_str()),
        username: i.data.username.as_deref(),
        display: i.data.display_username.as_deref(),
        now,
    };
    let failure = || {
        error(
            S::INTERNAL_SERVER_ERROR,
            "FAILED_TO_CREATE_USER",
            "Failed to create user",
        )
    };
    if a.adapter
        .execute(tx, Admin(Op::Create(record)))
        .await
        .map_err(unavailable)?
        != 1
    {
        return Ok(failure());
    }
    if let Some(hash) = hash {
        let key = Uuid::now_v7().to_string();
        let account = system::Op::Credential {
            id: &key,
            user: &id,
            hash: &hash,
            now,
        };
        if a.adapter
            .execute(tx, System(account))
            .await
            .map_err(unavailable)?
            != 1
        {
            return Ok(failure());
        }
    }
    let Some(user) = profile::find(a, tx, &id).await? else {
        return Ok(failure());
    };
    Ok(Json(json!({"user":user})).into_response())
}
