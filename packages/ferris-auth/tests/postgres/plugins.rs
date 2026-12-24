use super::*;
#[path="directory.rs"]
mod directory;
use ferris_auth::adapters::Adapter;
pub(super) async fn check(app: &Router, c: &str, db: &Postgres, org: &str) {
    send(app, c, "admin/list-users", Value::Null, 200).await;
    let (list, _) = send(app, c, "organization/list", Value::Null, 200).await;
    assert_eq!(list[0]["id"], org);
    let (team, _) = send(
        app,
        c,
        "organization/create-team",
        json!({"name":"Group"}),
        200,
    )
    .await;
    assert_eq!(team["name"], "Group");
    super::revoke::membership(app, c, db, &team).await;
    directory::check(app,c).await;
    let wrong = uuid::Uuid::now_v7().to_string();
    let input = json!({"organizationId":wrong,"name":"Other"});
    send(app, c, "organization/create-team", input, 403).await;
    let (teams, _) = send(app, c, "organization/list-teams", Value::Null, 200).await;
    assert_eq!(teams.as_array().unwrap().len(), 1);
    let new = json!({"name":"Synthetic","organizationId":org,"configId":"organization"});
    let (key, _) = send(app, c, "api-key/create", new, 200).await;
    let conn = db.connection().unwrap();
    let adapter: Adapter = SeaOrmAdapter.into();
    let verify = |org: &str| {
        let org = org.to_string();
        let raw = key["key"].as_str().unwrap();
        let conn = &conn;
        async move {
            auth_api_key::verify_key_with(
                adapter.key_compiler(),
                conn,
                raw,
                "organization",
                &org,
                "workspace",
                "read",
            )
            .await
        }
    };
    assert!(verify(&wrong).await.is_err());
    let ok = verify(org).await.unwrap();
    assert_eq!(ok["key"]["requestCount"], 1);
    let del = json!({"keyId":key["id"],"configId":"organization"});
    send(app, c, "api-key/delete", del, 200).await;
    assert!(verify(org).await.is_err());
}
