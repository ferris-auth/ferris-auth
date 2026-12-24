use super::*;
use crate::storage::Row;
use auth_core::storage::org::invitations::{Draft, Invitations as Task};
mod create;
mod recipient;
mod resolve;

pub(super) struct Service<'a> {
    adapter: Adapter,
    db: &'a Connection,
    actor: &'a Actor,
    options: OrganizationOptions,
    session: &'a str,
}

pub(super) async fn route(
    adapter: Adapter,
    db: &Connection,
    actor: &Actor,
    options: OrganizationOptions,
    session: &str,
    path: &str,
    b: &Value,
) -> Result<Value> {
    let svc = Service {
        adapter,
        db,
        actor,
        options,
        session,
    };
    match path {
        "/organization/invite-member" => svc.create(b).await,
        "/organization/cancel-invitation" => svc.cancel(b).await,
        "/organization/get-invitation"
        | "/organization/list-user-invitations"
        | "/organization/accept-invitation"
        | "/organization/reject-invitation" => svc.recipient(path, b).await,
        _ => Err(err(404, "NOT_FOUND")),
    }
}

fn missing() -> ApiError {
    err(400, "INVITATION_NOT_FOUND")
}
fn op(t: Task<'_>) -> Operation<'_> {
    Operation::Org(Op::Invite(t))
}

impl Service<'_> {
    async fn one(&self, task: Task<'_>) -> Result<Row> {
        self.adapter
            .query(self.db, op(task))
            .await?
            .next()
            .await?
            .ok_or_else(missing)
    }
    async fn write(&self, task: Task<'_>) -> Result<()> {
        if self.adapter.execute(self.db, op(task)).await? != 1 {
            return Err(missing());
        }
        Ok(())
    }
    fn value(&self, row: &Row) -> Result<Value> {
        let mut v = json!({"id":row.get::<String>(0)?,"email":row.get::<String>(1)?,
            "role":row.get::<Option<String>>(2)?,"status":row.get::<String>(3)?,
            "inviterId":row.get::<String>(4)?,"createdAt":date(row.get(5)?)?,
            "expiresAt":date(row.get(6)?)?,"organizationId":row.get::<String>(7)?});
        if self.options.teams {
            v["teamId"] = json!(row.get::<Option<String>>(8)?);
        }
        Ok(v)
    }
    async fn load(&self, id: &str) -> Result<(Value, i64)> {
        let row = self.one(Task::One(id, self.options.teams)).await?;
        if row.get::<String>(3)? != "pending" {
            return Err(missing());
        }
        Ok((self.value(&row)?, row.get(6)?))
    }
    async fn cancel(&self, b: &Value) -> Result<Value> {
        let denied = "YOU_ARE_NOT_ALLOWED_TO_CANCEL_THIS_INVITATION";
        self.actor.require_admin(denied)?;
        let id = input(b, "invitationId")?;
        let (mut value, _) = self.load(id).await?;
        if value["organizationId"] != self.actor.org {
            return Err(missing());
        }
        if value["role"] == "owner" && self.actor.role != "owner" {
            return Err(err(403, denied));
        }
        self.write(Task::Resolve(id, &self.actor.org, "canceled")).await?;
        value["status"] = json!("canceled");
        Ok(value)
    }
}
