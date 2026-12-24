use super::*;
use auth_core::storage::admin::{SESSION_FIELDS, actions::Action};

pub(super) fn build(op: Action<'_>) -> Result<(String, Vec<Value>)> {
    match op {
        Action::Delete(id) => bind!(
            "DELETE FROM user WHERE id=? AND role='user'
             AND id NOT IN (SELECT userId FROM member)
             AND id NOT IN (SELECT inviterId FROM invitation)",id),
        Action::Accounts(id) => bind!("DELETE FROM account WHERE userId=?",id),
        Action::Member(id,org) => bind!(
            "SELECT id FROM human_member WHERE userId=? AND organizationId=? AND role='member'",
            id,org),
        Action::Start{id,token,actor,target,org,now,expires} => bind!(
            "INSERT INTO session(id,token,impersonatedBy,userId,activeOrganizationId,createdAt,updatedAt,expiresAt)
             VALUES(?,?,?,?,?,?,?,?)",id,token,actor,target,org,now,now,expires),
        Action::View(token,actor,org,now) => bind!(
            format!("SELECT {} FROM session WHERE token=? AND impersonatedBy=?
                     AND activeOrganizationId=? AND expiresAt>?", SESSION_FIELDS.join(",")),
            token,actor,org,now),
    }
}

pub(super) fn expire_ban(id: &str, now: i64) -> Result<(String, Vec<Value>)> {
    bind!(
        "UPDATE user SET banned=0,banReason=NULL,banExpires=NULL
         WHERE id=? AND role IN ('user','admin','superadmin') AND banned=1 AND banExpires<?",
        id, now
    )
}
