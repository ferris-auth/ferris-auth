use super::*;
use crate::{
    adapters::Operation::{Admin, System},
    storage::Connection,
};
use auth_core::storage::{
    admin::{Field, NewUser, Op, Plan},
    system,
};
use uuid::Uuid;

async fn exists(auth: &Auth, tx: &Connection, field: Field, value: &str) -> libsql::Result<bool> {
    let plan = Plan {
        filter: Some((field, false, value.to_owned())),
        ..Plan::default()
    };
    let mut rows = auth.adapter.query(tx, Admin(Op::Count(&plan))).await?;
    let row = rows.next().await?.ok_or(libsql::Error::InvalidColumnType)?;
    Ok(row.get::<i64>(0)? != 0)
}

pub(super) async fn register(
    auth: &Auth,
    tx: &Connection,
    profile: Profile,
    hash: &str,
) -> AuthResult<Response> {
    if let Some(username) = profile.username.as_deref()
        && exists(auth, tx, Field::Username, username)
            .await
            .map_err(unavailable)?
    {
        return Ok(error(
            StatusCode::BAD_REQUEST,
            "USERNAME_IS_ALREADY_TAKEN",
            "Username is already taken. Please try another.",
        ));
    }
    // Do not disclose that an address already exists or return its stored profile.
    if exists(auth, tx, Field::Email, &profile.email)
        .await
        .map_err(unavailable)?
    {
        return Ok(Json(profile.response()).into_response());
    }
    let id = &profile.id;
    let user = NewUser {
        id,
        name: &profile.name,
        email: &profile.email,
        role: "user",
        username: profile.username.as_deref(),
        display: profile.display.as_deref(),
        now: profile.now,
    };
    if auth
        .adapter
        .execute(tx, Admin(Op::Create(user)))
        .await
        .map_err(unavailable)?
        != 1
    {
        return Err(unavailable("Signup user insert did not affect one row"));
    }
    let account = Uuid::now_v7().to_string();
    let credential = system::Op::Credential {
        id: &account,
        user: id,
        hash,
        now: profile.now,
    };
    if auth
        .adapter
        .execute(tx, System(credential))
        .await
        .map_err(unavailable)?
        != 1
    {
        return Err(unavailable(
            "Signup credential insert did not affect one row",
        ));
    }
    Ok(Json(profile.response()).into_response())
}
