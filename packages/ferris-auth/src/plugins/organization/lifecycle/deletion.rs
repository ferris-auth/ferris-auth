use super::*;

pub(crate) struct PreparedDeletion {
    organization: String,
    response: Value,
}

impl Configured {
    pub(crate) async fn prepare_deletion(
        self,
        adapter: Adapter,
        db: &Connection,
        session: &str,
        body: &Value,
    ) -> Result<PreparedDeletion> {
        // Keep the established active-organization check, including on standalone.
        let actor = self.actor(adapter, db, session, body).await?;
        PreparedDeletion::prepare(adapter, db, &actor, body, self.0).await
    }
}

impl PreparedDeletion {
    pub(super) async fn prepare(
        adapter: Adapter,
        db: &Connection,
        actor: &Actor,
        body: &Value,
        options: OrganizationOptions,
    ) -> Result<Self> {
        if options.disable_organization_deletion {
            return Err(err(404, "ORGANIZATION_DELETION_DISABLED"));
        }
        input(body, "organizationId")?;
        if actor.role != "owner" {
            return Err(err(403, "YOU_ARE_NOT_ALLOWED_TO_DELETE_THIS_ORGANIZATION"));
        }
        let organization = actor.org.clone();
        let selected = json!({"organizationId": organization});
        let response = members::select(adapter, db, actor, &selected).await?;
        Ok(Self {
            organization,
            response,
        })
    }

    pub(crate) fn organization(&self) -> &str {
        &self.organization
    }

    pub(crate) async fn execute(self, adapter: Adapter, db: &Connection) -> Result<Value> {
        // The bootstrap organization continues to anchor the strict membership profile.
        let delete = Operation::Org(Op::Lifecycle(Change::Delete(&self.organization)));
        if adapter.execute(db, delete).await? != 1 {
            return Err(err(403, "YOU_ARE_NOT_ALLOWED_TO_DELETE_THIS_ORGANIZATION"));
        }
        Ok(self.response)
    }
}
