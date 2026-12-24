use super::*;

// The enclosing transaction has already verified the live actor and ownership.
pub(super) async fn change(
    db: Store<'_, impl Compiler>,
    id: &str,
    name: Option<&str>,
    enable: bool,
) -> Result<Value> {
    let at = now();
    let changed = db.execute(Op::SwitchManual { id, enable, at }).await?;
    match (changed, enable) {
        (1, false) => {
            if db.execute(Op::MarkManual(id)).await? != 1 {
                return Err(err(500, "DATABASE_ERROR"));
            }
        }
        (1, true) => {}
        (0, true) => return Err(err(400, "KEY_REACTIVATION_FORBIDDEN")),
        (0, false) => {
            // Repeated disable is idempotent. Never acquire new provenance.
            if output::load(db, id).await?["enabled"] != false {
                return Err(err(404, "KEY_NOT_FOUND"));
            }
        }
        _ => return Err(err(500, "DATABASE_ERROR")),
    }
    if let Some(name) = name {
        if db.execute(Op::Edit(id, Some(name), false, at)).await? != 1 {
            return Err(err(404, "KEY_NOT_FOUND"));
        }
    }
    output::load(db, id).await
}
