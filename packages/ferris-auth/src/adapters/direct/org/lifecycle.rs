use super::*;
use auth_core::storage::org::lifecycle::Change::{self, *};

pub(super) fn build(change: Change<'_>) -> Result<(String, Vec<Value>)> {
    match change {
        Edit {
            org,
            name,
            slug,
            logo,
            metadata,
        } => bind!(
            "UPDATE organization SET name=?,slug=?,logo=?,metadata=? WHERE id=?",
            name,
            slug,
            logo,
            metadata,
            org
        ),
        Delete(org) => bind!(
            "DELETE FROM organization WHERE id=?1 AND EXISTS
             (SELECT 1 FROM auth_install WHERE organizationId IS NOT NULL AND organizationId<>?1)",
            org
        ),
        AddMember {
            id,
            org,
            user,
            role,
            at,
        } => bind!(
            "INSERT INTO member(id,organizationId,userId,role,createdAt) VALUES(?,?,?,?,?)",
            id,
            org,
            user,
            role,
            at
        ),
        Size(org) => bind!("SELECT count(*) FROM member WHERE organizationId=?", org),
    }
}
