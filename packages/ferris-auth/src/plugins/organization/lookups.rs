use super::*;
pub(super) async fn lookup(
    adapter: Adapter,
    db: &Connection,
    a: &Actor,
    path: &str,
    b: &Value,
) -> Result<Value> {
    match path {
        "/organization/get-active-member-role" => {
            let id = if b.get("userId").is_some() {
                input(b, "userId")?
            } else {
                &a.user
            };
            let role = adapter
                .query(db, Operation::Org(Op::Role(id, &a.org)))
                .await?
                .next()
                .await?
                .ok_or(err(403, "YOU_ARE_NOT_A_MEMBER_OF_THIS_ORGANIZATION"))?
                .get::<String>(0)?;
            Ok(json!({"role": role}))
        }
        "/organization/check-slug" => {
            let slug = input(b, "slug")?;
            if adapter
                .query(db, Operation::Org(Op::Slug(slug)))
                .await?
                .next()
                .await?
                .is_some()
            {
                Err(err(400, "ORGANIZATION_SLUG_ALREADY_TAKEN"))
            } else {
                Ok(json!({"status":true}))
            }
        }
        _ => Err(err(404, "NOT_FOUND")),
    }
}
