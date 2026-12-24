use super::*;
#[path = "invitations.rs"]
mod invitations;
pub(crate) fn registration(teams: bool) -> auth_core::Plugin {
    organization_with(OrganizationOptions {
        teams,
        active_teams: teams,
        maximum_teams:Some(2),
        maximum_members_per_team:Some(2),
        allow_user_to_create_organization: true,
        disable_organization_deletion: false,
        ..Default::default()
    })
}

pub(super) async fn check(app: &Router, c: &str, home: &str, db: &Postgres) {
    let login = json!({"username":"fixture","password":PASSWORD});
    let (_, other) = send(app, "", "sign-in/username", login, 200).await;
    let create = json!({"name":"Second","slug":"second","metadata":{"value":true},"keepCurrentActiveOrganization":true});
    let made = send(app, &other, "organization/create", create.clone(), 200)
        .await
        .0;
    let first = send(app, &other, "organization/get-active-member", Value::Null, 200)
        .await
        .0;
    assert_eq!(first["organizationId"], home);
    send(app, &other, "organization/create", create, 400).await;
    let target = json!({"organizationId":made["id"]});
    send(app, &other, "organization/set-active", target.clone(), 200).await;
    let change = json!({"data":{"name":"Updated","logo":"https://example.test/logo"}});
    let edited = send(app, &other, "organization/update", change, 200).await.0;
    assert_eq!(edited["name"], "Updated");
    assert_eq!(edited["metadata"], json!({"value":true}));
    invitations::check(app, c, &other, db).await;
    send(app, c, "organization/delete", target.clone(), 403).await;
    send(app, &other, "organization/delete", target, 200).await;
    assert!(
        send(app, &other, "get-session", Value::Null, 200)
            .await
            .0
            .is_null()
    );
    let left = send(app, c, "organization/list", Value::Null, 200).await.0;
    assert_eq!(left.as_array().unwrap().len(), 1);
    assert_eq!(left[0]["id"], home);
}
