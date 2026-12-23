use super::*;
pub(super) async fn route(db: &Connection, a: &Actor, path: &str, b: &Value) -> Result<Value> {
    if b.get("userId").is_some() {
        return Err(err(401, "UNAUTHORIZED_SESSION"));
    }
    let config = input(b, "configId")?;
    let reference = match config {
        "user" => a.user.as_str(),
        "organization" => {
            if path != "/api-key/delete" && b.get("organizationId").is_none() {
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
        "/api-key/create" => issue::create(db, a, b, config, reference).await,
        "/api-key/delete" => {
            let key = input(b, "keyId")?;
            let count = db
                .execute(
                    "DELETE FROM apikey WHERE id=? AND configId=? AND referenceId=?
                AND EXISTS(SELECT 1 FROM key_scope WHERE keyId=apikey.id
                AND organizationId=? AND (apikey.configId='organization' OR issuerId=?))",
                    params![key, config, reference, a.org.as_str(), a.user.as_str()],
                )
                .await?;
            if count != 1 {
                return Err(err(404, "KEY_NOT_FOUND"));
            }
            Ok(json!({"success":true}))
        }
        "/api-key/list" => {
            let mut rows = db
                .query(
                    "SELECT id,name,start,enabled,expiresAt,requestCount FROM apikey
                JOIN key_scope ON keyId=apikey.id WHERE configId=? AND referenceId=?
                AND organizationId=? AND (configId='organization' OR issuerId=?) ORDER BY id",
                    params![config, reference, a.org.as_str(), a.user.as_str()],
                )
                .await?;
            let mut keys = Vec::new();
            while let Some(row) = rows.next().await? {
                keys.push(json!({"id":row.get::<String>(0)?,"configId":config,
                    "name":row.get::<Option<String>>(1)?,"referenceId":reference,
                    "start":row.get::<Option<String>>(2)?,"enabled":row.get::<i64>(3)?==1,
                    "expiresAt":row.get::<Option<i64>>(4)?,"requestCount":row.get::<i64>(5)?}));
            }
            Ok(json!({"apiKeys":keys,"total":keys.len()}))
        }
        _ => Err(err(404, "NOT_FOUND")),
    }
}
