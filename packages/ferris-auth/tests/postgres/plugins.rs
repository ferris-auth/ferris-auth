#[path = "key_manual.rs"]
mod key_manual;
use super::*;
#[path = "paging.rs"]
mod paging;
#[path = "key_expiry.rs"]
mod key_expiry;
#[path = "key_policy.rs"]
mod key_policy;
#[path = "directory.rs"]
mod directory;
#[path="lifecycle.rs"]
pub(super) mod lifecycle;
use ferris_auth::adapters::Adapter;
pub(super) async fn check(app: &Router, c: &str, db: &Postgres, org: &str) {
    send(app, c, "admin/list-users", Value::Null, 200).await;
    let (list, _) = send(app, c, "organization/list", Value::Null, 200).await;
    assert_eq!(list[0]["id"], org);
    let (team, _) = send(app, c, "organization/create-team", json!({"name":"Group"}), 200).await;
    assert_eq!(team["name"], "Group");
    super::revoke::membership(app, c, db, &team).await;
    directory::check(app, c).await;
    paging::check(app, c).await;
    key_manual::check(app, c, db).await;
    key_policy::check(app, c, db, org).await;
    key_expiry::check(app, c, db, org).await;
    lifecycle::check(app,c,org,db).await;
    let wrong = uuid::Uuid::now_v7().to_string();
    let input = json!({"organizationId":wrong,"name":"Other"});
    send(app, c, "organization/create-team", input, 403).await;
    let (teams, _) = send(app, c, "organization/list-teams", Value::Null, 200).await;
    assert_eq!(teams.as_array().unwrap().len(), 1);
    let new = json!({"name":"Synthetic","organizationId":org,"configId":"organization"});
    let (key, _) = send(app, c, "api-key/create", new, 200).await;
    let read = format!(
        "api-key/get?configId=organization&id={}",
        key["id"].as_str().unwrap()
    );
    let detail = send(app, c, &read, Value::Null, 200).await.0;
    assert_eq!(detail["id"], key["id"]);
    assert!(detail.get("key").is_none());
    let edit = json!({"keyId":key["id"],"configId":"organization","name":"Updated"});
    let out = send(app, c, "api-key/update", edit, 200).await.0;
    assert_eq!(out["name"], "Updated");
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
    let disable = json!({"keyId":key["id"],"configId":"organization","enabled":false});
    send(app, c, "api-key/update", disable, 200).await;
    assert!(verify(org).await.is_err());
    let cleanup = auth_api_key::delete_all_expired_api_keys(adapter.key_compiler(), &conn)
        .await
        .unwrap();
    assert_eq!(cleanup, json!({"success":true,"error":null}));
    let del = json!({"keyId":key["id"],"configId":"organization"});
    send(app, c, "api-key/delete", del, 200).await;
    assert!(verify(org).await.is_err());
}
