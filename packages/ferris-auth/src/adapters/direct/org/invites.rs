use super::*;
use auth_core::storage::org::invitations::Invitations::{
    self as Task, Extend, Inbox, InsertDraft, One, Recipient, Resolve, Tenant,
};

pub(super) fn build(op: Task<'_>) -> Result<(String, Vec<Value>)> {
    match op {
        Recipient(user) => bind!("SELECT email,emailVerified FROM user WHERE id=?", user),
        Tenant(org) => bind!("SELECT name,slug FROM organization WHERE id=?", org),
        One(id, teams) => bind!(query(teams, "id=?"), id),
        Inbox(email, teams) => bind!(query(teams, "email=? AND status='pending' ORDER BY id"), email),
        InsertDraft(d) => {
            let base =
                "INSERT INTO invitation(id,organizationId,inviterId,email,role,createdAt,expiresAt,status";
            if let Some(team) = d.team {
                bind!(
                    format!("{base},teamId) VALUES(?,?,?,?,?,?,?,'pending',?)"),
                    d.id,
                    d.org,
                    d.inviter,
                    d.email,
                    d.role,
                    d.at,
                    d.expires,
                    team
                )
            } else {
                bind!(
                    format!("{base}) VALUES(?,?,?,?,?,?,?,'pending')"),
                    d.id,
                    d.org,
                    d.inviter,
                    d.email,
                    d.role,
                    d.at,
                    d.expires
                )
            }
        }
        Resolve(id, org, status) => bind!(
            "UPDATE invitation SET status=? WHERE id=? AND organizationId=? AND status='pending'",
            status,
            id,
            org
        ),
        Extend(id, org, expiry) => bind!(
            "UPDATE invitation SET expiresAt=? WHERE id=? AND organizationId=? AND status='pending'",
            expiry,
            id,
            org
        ),
    }
}

fn query(teams: bool, filter: &str) -> String {
    let team = if teams { ",teamId" } else { "" };
    format!(
        "SELECT id,email,role,status,inviterId,createdAt,expiresAt,organizationId{team}
        FROM invitation WHERE {filter}"
    )
}
