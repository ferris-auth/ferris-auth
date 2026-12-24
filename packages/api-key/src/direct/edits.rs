use super::*;

pub(super) fn build(op: Op<'_>) -> Result<(String, Vec<Value>)> {
    match op {
        Edit(id, name, true, time) => bind!(
            "UPDATE apikey SET name=COALESCE(?,name),enabled=0,updatedAt=? WHERE id=?",
            name,
            time,
            id
        ),
        Edit(id, name, false, time) => bind!(
            "UPDATE apikey SET name=COALESCE(?,name),updatedAt=? WHERE id=?",
            name,
            time,
            id
        ),
        SwitchManual { id, enable, at } => bind!(
            sql::switch_manual(enable),
            i64::from(enable),
            at,
            id,
            i64::from(!enable),
            at
        ),
        MarkManual(id) => bind!("INSERT INTO key_manual_disable(keyId) VALUES(?)", id),
        _ => Err(libsql::Error::Misuse(
            "API key edit operation required".into(),
        )),
    }
}
