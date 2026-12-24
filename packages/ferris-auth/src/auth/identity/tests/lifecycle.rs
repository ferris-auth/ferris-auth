use super::*;
use crate::{
    adapters::selected,
    plugins::{OrganizationOptions, organization::Organization},
};

const NEW: &str = "/organization/create";
const UPDATE: &str = "/organization/update";
const DELETE: &str = "/organization/delete";
const LIST: &str = "/organization/list";

fn options() -> OrganizationOptions {
    OrganizationOptions {
        teams: true,
        allow_user_to_create_organization: true,
        disable_organization_deletion: false,
        organization_limit: Some(2),
        ..Default::default()
    }
}

#[tokio::test]
async fn lifecycle_options_and_rollback() {
    let (_d, app, db, c) = native::configured(options()).await;
    let write = |p, data| post(&app, &c, p, data);
    let home = get(&app, &c, LIST).await[0].clone();
    assert_eq!(
        write(DELETE, json!({"organizationId":home["id"]})).await.status(),
        403
    );
    let mut create = json!({"name":"Example","slug":"sample","metadata":{"tier":"one"}});
    let mut invalid = create.clone();
    invalid["logo"] = json!("file:///not-allowed");
    assert_eq!(write(NEW, invalid).await.status(), 400);
    assert_eq!(get(&app, &c, LIST).await, json!([home]));
    db.execute_batch(
        "CREATE TRIGGER skip_seat BEFORE INSERT ON teamMember BEGIN SELECT RAISE(IGNORE); END;",
    )
    .await
    .unwrap();
    assert_eq!(write(NEW, create.clone()).await.status(), 500);
    assert_eq!(get(&app, &c, LIST).await, json!([home]));
    db.execute_batch("DROP TRIGGER skip_seat").await.unwrap();
    create["userId"] = json!(uuid::Uuid::now_v7().to_string());
    let made = body(write(NEW, create.clone()).await).await;
    assert_eq!(made["members"][0]["role"], "owner");
    assert_eq!(made["metadata"], create["metadata"]);
    assert_eq!(made.get("logo"), Some(&Value::Null));
    let active = get(&app, &c, "/organization/get-active-member").await;
    assert_eq!(active["organizationId"], made["id"]);
    assert_eq!(active["userId"], made["members"][0]["userId"]);
    assert_eq!(
        get(&app, &c, "/organization/list-user-teams").await[0]["name"],
        "Example"
    );
    let listed = get(&app, &c, "/organization/list-teams").await;
    let detail = get(&app, &c, "/organization/get-full-organization").await;
    let team = &listed[0];
    assert_eq!(team.get("updatedAt"), Some(&Value::Null));
    assert!(team.get("memberCount").is_none());
    assert_eq!(detail["teams"][0]["id"], team["id"]);
    assert_eq!(detail["teams"][0]["memberCount"], 1);
    assert_eq!(detail["teams"][0].get("updatedAt"), Some(&Value::Null));
    let edit = json!({"teamId":team["id"],"data":{"name":"Updated Team"}});
    let changed = body(write("/organization/update-team", edit).await).await;
    assert!(changed["updatedAt"].is_string());
    let limit = body(write(NEW, create).await).await;
    assert_eq!(
        limit["code"],
        "YOU_HAVE_REACHED_THE_MAXIMUM_NUMBER_OF_ORGANIZATIONS"
    );
    let other = json!({"organizationId":home["id"],"data":{"name":"Other"}});
    assert_eq!(write(UPDATE, other).await.status(), 403);
    let clash = json!({"data":{"slug":home["slug"]}});
    assert_eq!(
        body(write(UPDATE, clash).await).await["code"],
        "ORGANIZATION_SLUG_ALREADY_TAKEN"
    );
    let edit = json!({"data":{"slug":"updated","name":"Changed","id":"bad"}});
    let row = body(write(UPDATE, edit).await).await;
    assert_eq!(row["id"], made["id"]);
    assert_eq!(row["metadata"], made["metadata"]);
    assert_eq!(row["slug"], "updated");
    let target = json!({"organizationId":made["id"]});
    assert_eq!(body(write(DELETE, target).await).await["name"], "Changed");
    assert!(get(&app, &c, "/get-session").await.is_null());
    assert_eq!(request(&app, Method::GET, LIST, &c, None).await.status(), 401);
}
mod member;
