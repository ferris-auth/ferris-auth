use super::*;
pub(super) async fn route(db: Store<'_, impl Compiler>, a: &Actor, path: &str, b: &Value, manual: bool) -> Result<Value> {
    if b.get("userId").is_some() {
        return Err(err(401, "UNAUTHORIZED_SESSION"));
    }
    let config = input(b, "configId")?;
    let reference = match config {
        "user" => a.user.as_str(),
        "organization" => {
            if !matches!(path, "/api-key/get" | "/api-key/update" | "/api-key/delete")
                && b.get("organizationId").is_none()
            {
                return Err(err(400, "ORGANIZATION_ID_REQUIRED"));
            }
            if a.role != "owner" {
                return Err(err(403, "INSUFFICIENT_API_KEY_PERMISSIONS"));
            }
            a.org.as_str()
        }
        _ => return Err(err(400, "INVALID_CONFIG_ID")),
    };
    match path {
        "/api-key/get" | "/api-key/update" => manage::edit(db, a, path, b, config, reference, manual).await,
        "/api-key/create" => issue::create(db, a, b, config, reference).await,
        "/api-key/delete" => {
            let key = input(b, "keyId")?;
            let count = db
                .execute(Op::Delete(key, config, reference, &a.org, &a.user))
                .await?;
            if count != 1 {
                return Err(err(404, "KEY_NOT_FOUND"));
            }
            Ok(json!({"success":true}))
        }
        "/api-key/list" => crate::list::read(db, a, b, config, reference).await,
        _ => Err(err(404, "NOT_FOUND")),
    }
}
