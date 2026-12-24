use super::*;

impl Service<'_> {
    pub(super) async fn recipient(&self, path: &str, b: &Value) -> Result<Value> {
        let list = path == "/organization/list-user-invitations";
        let get = path == "/organization/get-invitation";
        if list && b.get("email").is_some() {
            return Err(err(400, "VALIDATION_ERROR"));
        }
        let row = self.one(Task::Recipient(&self.actor.user)).await?;
        if row.get::<i64>(1)? != 1 {
            return Err(err(
                403,
                if list || get {
                    "EMAIL_VERIFICATION_REQUIRED_FOR_INVITATION"
                } else {
                    "EMAIL_VERIFICATION_REQUIRED_BEFORE_ACCEPTING_OR_REJECTING_INVITATION"
                },
            ));
        }
        let email = row.get::<String>(0)?.to_ascii_lowercase();
        if list {
            return self.inbox(&email).await;
        }
        let id = input(b, if get { "id" } else { "invitationId" })?;
        let (mut invite, expiry) = self.load(id).await?;
        if expiry <= now() {
            return Err(missing());
        }
        if !input_email(&invite)?.eq_ignore_ascii_case(&email) {
            return Err(err(403, "YOU_ARE_NOT_THE_RECIPIENT_OF_THE_INVITATION"));
        }
        let org = input(&invite, "organizationId")?;
        if get {
            let creator = self.inviter(&invite).await?;
            let org = self.one(Task::Tenant(org)).await?;
            invite["organizationName"] = json!(org.get::<String>(0)?);
            invite["organizationSlug"] = json!(org.get::<String>(1)?);
            invite["inviterEmail"] = json!(creator);
            return Ok(invite);
        }
        if path == "/organization/accept-invitation" {
            return self.accept(invite).await;
        }
        self.write(Task::Resolve(id, org, "rejected")).await?;
        invite["status"] = json!("rejected");
        Ok(json!({"invitation":invite,"member":null}))
    }
    async fn inbox(&self, email: &str) -> Result<Value> {
        let mut rows = self
            .adapter
            .query(self.db, op(Task::Inbox(email, self.options.teams)))
            .await?;
        let mut out = vec![];
        while let Some(row) = rows.next().await? {
            if row.get::<i64>(6)? > now() {
                out.push(self.value(&row)?)
            }
        }
        drop(rows);
        for invite in &mut out {
            let name = self
                .one(Task::Tenant(input(invite, "organizationId")?))
                .await?
                .get::<String>(0)?;
            invite["organizationName"] = json!(name);
        }
        Ok(json!(out))
    }
}
fn input_email(invite: &Value) -> Result<&str> {
    invite["email"].as_str().ok_or_else(missing)
}
