use super::*;
use auth_core::storage::admin::NewUser;

pub(super) fn insert(db: DbBackend, row: NewUser<'_>) -> Statement {
    db.build(
        Query::insert()
            .into_table("user")
            .columns([
                "id",
                "name",
                "email",
                "emailVerified",
                "role",
                "createdAt",
                "updatedAt",
                "username",
                "displayUsername",
            ])
            .values_panic([
                row.id.into(),
                row.name.into(),
                row.email.into(),
                false.into(),
                row.role.into(),
                row.now.into(),
                row.now.into(),
                row.username.into(),
                row.display.into(),
            ]),
    )
}
