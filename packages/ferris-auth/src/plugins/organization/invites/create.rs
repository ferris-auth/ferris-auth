use super::*;
impl Service<'_> {
    pub(super) async fn create(&self, b: &Value) -> Result<Value> {
        let a = self.actor;
        a.require_admin("YOU_ARE_NOT_ALLOWED_TO_INVITE_USERS_TO_THIS_ORGANIZATION")?;
        let email = b["email"]
            .as_str()
            .and_then(crate::auth::credentials::normalize_email)
            .filter(|e| e.split_once('@').unwrap().1.contains('.'))
            .ok_or(err(400, "INVALID_EMAIL"))?;
        let role = input(b, "role")?;
        let denied = err(403, "YOU_ARE_NOT_ALLOWED_TO_INVITE_USER_WITH_THIS_ROLE");
        if !matches!(role, "member" | "admin" | "owner") {
            return Err(err(400, "ROLE_NOT_FOUND"));
        }
        if role == "owner" && a.role != "owner" {
            return Err(denied);
        }
        let resend = match b.get("resend") {
            None => false,
            Some(Value::Bool(v)) => *v,
            _ => return Err(err(400, "VALIDATION_ERROR")),
        };
        let exists = |task| async move {
            Ok::<bool, ApiError>(
                self.adapter
                    .query(self.db, Operation::Org(task))
                    .await?
                    .next()
                    .await?
                    .is_some(),
            )
        };
        if exists(Op::Target(&a.org, &email)).await? {
            return Err(err(400, "USER_IS_ALREADY_A_MEMBER_OF_THIS_ORGANIZATION"));
        }
        let team = b.get("teamId").map(|_| input(b, "teamId")).transpose()?;
        if let Some(team) = team {
            if !self.options.teams || !exists(Op::Team(team, &a.org)).await? {
                return Err(err(400, "TEAM_NOT_FOUND"));
            }
        }
        if let Some(team) = team {
            limits::seat(self.adapter, self.db, &a.org, team, None, self.options).await?;
        }
        let at = now();
        let expires = at + i64::from(self.options.invitation_expires_in) * 1000;
        if expires <= at {
            return Err(err(400, "VALIDATION_ERROR"));
        }
        let mut count = 0;
        let mut prior = None;
        let query = Operation::Org(Op::Invitations(&a.org, false));
        let mut rows = self.adapter.query(self.db, query).await?;
        while let Some(r) = rows.next().await? {
            if r.get::<String>(3)? != "pending" || r.get::<i64>(6)? <= at {
                continue;
            }
            count += 1;
            if r.get::<String>(1)? == email {
                if !resend {
                    return Err(err(400, "USER_IS_ALREADY_INVITED_TO_THIS_ORGANIZATION"));
                }
                if r.get::<Option<String>>(2)?.as_deref() == Some("owner") && a.role != "owner" {
                    return Err(denied);
                }
                prior = Some(r.get::<String>(0)?);
            }
        }
        drop(rows);
        let key = if let Some(key) = prior {
            self.write(Task::Extend(&key, &a.org, expires)).await?;
            key
        } else {
            if count >= self.options.invitation_limit {
                return Err(err(403, "INVITATION_LIMIT_REACHED"));
            }
            let key = id();
            self.write(Task::InsertDraft(Draft {
                id: &key,
                org: &a.org,
                inviter: &a.user,
                email: &email,
                role,
                team,
                at,
                expires,
            }))
            .await?;
            key
        };
        Ok(self.load(&key).await?.0)
    }
}
