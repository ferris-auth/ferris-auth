//! Fresh standalone SQLite only. The insert guard still requires a selected seat.
pub(super) fn guards() -> String {
    let mut sql = include_str!("unselected.sql").to_owned();
    let deny = [
        "id",
        "userId",
        "impersonatedBy",
        "activeOrganizationId",
        "activeTeamId",
    ]
    .map(super::policy::uuid)
    .join(" OR ");
    sql.push_str(&format!(
        include_str!("trigger.sql"),
        table = "session",
        event = "UPDATE",
        deny = deny,
    ));
    sql
}
