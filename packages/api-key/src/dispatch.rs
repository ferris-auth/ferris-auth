use super::*;

pub async fn call(db: &impl Source, session_id: &str, path: &str, body: Value) -> Result<Value> {
    call_with(direct::build, db, session_id, path, body).await
}
pub async fn call_with(
    compile: impl Compiler,
    db: &impl Source,
    session_id: &str,
    path: &str,
    body: Value,
) -> Result<Value> {
    scoped(compile, db, session_id, path, body, false).await
}

/// Standalone management for an installed, recognized provenance schema.
pub async fn call_standalone_with(
    compile: impl Compiler,
    db: &impl Source,
    session_id: &str,
    path: &str,
    body: Value,
) -> Result<Value> {
    scoped(compile, db, session_id, path, body, true).await
}

async fn scoped(
    compile: impl Compiler,
    db: &impl Source,
    session_id: &str,
    path: &str,
    body: Value,
    manual: bool,
) -> Result<Value> {
    let tx = db
        .auth_connection()
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .await?;
    let result = dispatch(Store(&tx, compile), session_id, path, &body, manual).await;
    if result.is_ok() {
        tx.commit().await?;
    } else {
        tx.rollback().await?;
    }
    result
}
pub(super) async fn dispatch(
    db: Store<'_, impl Compiler>,
    session: &str,
    path: &str,
    b: &Value,
    manual: bool,
) -> Result<Value> {
    let row = db
        .query(Op::Actor(session, now()))
        .await?
        .next()
        .await?
        .ok_or(err(401, "UNAUTHORIZED"))?;
    let user = row.get::<String>(0)?;
    let active = row.get::<Option<String>>(1)?;
    let org = active.ok_or(err(400, "NO_ACTIVE_ORGANIZATION"))?;
    let denied = err(403, "YOU_ARE_NOT_ALLOWED_TO_ACCESS_THIS_ORGANIZATION");
    if b.get("organizationId").is_some_and(|v| v != &org) {
        return Err(denied);
    }
    let role = db
        .query(Op::Role(&user, &org))
        .await?
        .next()
        .await?
        .ok_or(denied)?
        .get(0)?;
    let a = Actor { user, org, role };
    keys::route(db, &a, path, b, manual).await
}
