mod common;
use auth_core::storage::keys::Op;
use ferris_auth::{adapters::Adapter, plugins::organization::Organization};
use common::{json, setup};

fn compiler(op: Op<'_>) -> libsql::Result<(String, Vec<libsql::Value>)> {
    #[cfg(feature = "sea-orm")]
    return auth_sea_orm::SeaOrmAdapter.libsql(auth_core::storage::Operation::Keys(op));
    #[cfg(not(feature = "sea-orm"))]
    auth_api_key::direct::build(op)
}

fn selected() -> Adapter {
    #[cfg(feature = "sea-orm")]
    return auth_sea_orm::SeaOrmAdapter.into();
    #[cfg(not(feature = "sea-orm"))]
    Adapter::default()
}

#[tokio::test]
async fn no_fallback_or_partial_insert() {
    let f = setup().await;
    let fail_scope = |op: Op<'_>| match op {
        Op::Scope(..) => Err(libsql::Error::InvalidColumnType),
        _ => compiler(op),
    };
    let data = json!({"configId":"user","name":"check"});
    let error = auth_api_key::call_with(fail_scope, &f.db, &f.owner, "/api-key/create", data)
        .await
        .unwrap_err();
    assert_eq!(error.code, "DATABASE_ERROR");
    assert!(
        f.db.query("SELECT id FROM apikey", ())
            .await
            .unwrap()
            .next()
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn member_and_team_projections() {
    let f = setup().await;
    let service = Organization { teams: true };
    let run = |path, b| service.call_with(selected(), &f.db, &f.owner, path, b);
    let team = run("/organization/list-teams", json!({})).await.unwrap()[0]["id"].clone();
    let body = json!({"teamId":team,"data":{"name":"A 'quoted' value"}});
    let changed = run("/organization/update-team", body).await.unwrap();
    assert_eq!(changed["name"], "A 'quoted' value");
    let members = run("/organization/list-team-members", json!({"teamId":team}))
        .await
        .unwrap();
    let me = run("/organization/get-active-member", json!({}))
        .await
        .unwrap();
    assert_eq!(members[0]["userId"], me["userId"]);
    assert_eq!(me["role"], "owner");
    assert_eq!(
        run("/organization/list-members", json!({})).await.unwrap()["total"],
        3
    );
    let seeded = service
        .provision_with(selected(), &f.db, &f.user, "Other", "other")
        .await
        .unwrap();
    assert_ne!(seeded["id"], f.org);
}

#[tokio::test]
async fn non_integer_quota_denied() {
    let f = setup().await;
    let data = json!({"configId":"user","name":"check"});
    let key = auth_api_key::call_with(compiler, &f.db, &f.owner, "/api-key/create", data)
        .await
        .unwrap();
    f.db.execute("UPDATE apikey SET remaining=1.5", ())
        .await
        .unwrap();
    let outcome = auth_api_key::verify_key_with(
        compiler,
        &f.db,
        key["key"].as_str().unwrap(),
        "user",
        &f.org,
        "workspace",
        "read",
    )
    .await;
    assert_eq!(outcome.unwrap_err().code, "INVALID_API_KEY");
}
