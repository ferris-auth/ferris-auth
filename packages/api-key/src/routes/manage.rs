use super::*;
#[path = "manual.rs"]
mod manual;

pub(super) async fn edit(
    db: Store<'_, impl Compiler>,
    actor: &Actor,
    path: &str,
    b: &Value,
    config: &str,
    reference: &str,
    manual: bool,
) -> Result<Value> {
    let write = path == "/api-key/update";
    let id = input(b, if write { "keyId" } else { "id" })?;
    if db
        .query(Op::Owned(id, config, reference, &actor.org, &actor.user))
        .await?
        .next()
        .await?
        .is_none()
    {
        return Err(err(404, "KEY_NOT_FOUND"));
    }
    if !write {
        return output::load(db, id).await;
    }
    for key in b.as_object().ok_or(err(400, "INVALID_INPUT"))?.keys() {
        match key.as_str() {
            "name" | "enabled" | "keyId" | "configId" | "organizationId" => {}
            "expiresIn" => return Err(err(400, "KEY_DISABLED_EXPIRATION")),
            _ => return Err(err(400, "SERVER_ONLY_PROPERTY")),
        }
    }
    let name = if let Some(name) = b.get("name") {
        Some(
            name.as_str()
                .filter(|n| (1..=32).contains(&n.encode_utf16().count()))
                .ok_or(err(400, "INVALID_NAME_LENGTH"))?,
        )
    } else {
        None
    };
    if manual {
        match b.get("enabled") {
            Some(Value::Bool(enable)) => return manual::change(db, id, name, *enable).await,
            Some(_) => return Err(err(400, "INVALID_INPUT")),
            None => {}
        }
    }
    let disabled = match b.get("enabled") {
        None => false,
        Some(Value::Bool(false)) => true,
        // Membership loss also disables keys. Never revive a revoked grant.
        Some(Value::Bool(true)) => return Err(err(400, "KEY_REACTIVATION_FORBIDDEN")),
        _ => return Err(err(400, "INVALID_INPUT")),
    };
    if name.is_none() && !disabled {
        return Err(err(400, "NO_VALUES_TO_UPDATE"));
    }
    if db.execute(Op::Edit(id, name, disabled, now())).await? != 1 {
        return Err(err(404, "KEY_NOT_FOUND"));
    }
    output::load(db, id).await
}

/// Explicit server maintenance. No request may supply the cutoff or executor.
pub async fn delete_all_expired_api_keys(compile: impl Compiler, db: &impl Source) -> Result<Value> {
    let c = db.auth_connection();
    let store = Store(&c, compile);
    store.execute(Op::Expired(now())).await?;
    Ok(json!({"success":true,"error":null}))
}
