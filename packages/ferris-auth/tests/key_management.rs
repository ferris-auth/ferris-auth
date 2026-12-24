mod common;
use common::*;
use ferris_auth::adapters::Adapter;

#[tokio::test]
async fn metadata_is_scoped_and_disable_is_terminal() {
    let f = setup().await;
    for config in ["user", "organization"] {
        let c = |session, path, b| call(&f.db, session, path, b);
        let create = json!({"name":"fixture","configId":config,"organizationId":f.org});
        let k = c(&f.owner, "/api-key/create", create).await.unwrap();
        let id = &k["id"];
        let read = "/api-key/get";
        let q = json!({"id":id,"configId":config});
        let key = c(&f.owner, read, q.clone()).await.unwrap();
        assert_eq!(key["id"], *id);
        assert!(key.get("key").is_none());
        assert!(c(&f.member, read, q.clone()).await.is_err());
        let write = "/api-key/update";
        let mut update = json!({"keyId":id,"configId":config,"name":"renamed"});
        assert!(c(&f.admin, write, update.clone()).await.is_err());
        let r = c(&f.owner, write, update.clone()).await.unwrap();
        assert_eq!(r["name"], "renamed");
        assert!(r.get("key").is_none());
        update["permissions"] = json!({"admin":["write"]});
        assert_eq!(
            c(&f.owner, write, update.clone()).await.unwrap_err().code,
            "SERVER_ONLY_PROPERTY"
        );
        update.as_object_mut().unwrap().remove("permissions");
        update["enabled"] = json!(false);
        assert_eq!(
            c(&f.owner, write, update.clone()).await.unwrap()["enabled"],
            false
        );
        update["enabled"] = json!(true);
        assert!(c(&f.owner, write, update).await.is_err());
        assert!(
            verify_key(
                &f.db,
                k["key"].as_str().unwrap(),
                config,
                &f.org,
                "workspace",
                "read"
            )
            .await
            .is_err()
        );
    }
}
#[tokio::test]
async fn maintenance_keeps_valid_keys() {
    let f = setup().await;
    for name in ["fresh", "expired"] {
        call(
            &f.db,
            &f.owner,
            "/api-key/create",
            json!({"name":name,"configId":"user"}),
        )
        .await
        .unwrap();
    }
    f.db.execute("UPDATE apikey SET expiresAt=1 WHERE name='expired'", ())
        .await
        .unwrap();
    #[cfg(feature = "sea-orm")]
    let a: Adapter = auth_sea_orm::SeaOrmAdapter.into();
    #[cfg(not(feature = "sea-orm"))]
    let a = Adapter::default();
    let result = auth_api_key::delete_all_expired_api_keys(a.key_compiler(), &f.db)
        .await
        .unwrap();
    assert_eq!(result, json!({"success":true,"error":null}));
    let r = call(&f.db, &f.owner, "/api-key/list", json!({"configId":"user"}))
        .await
        .unwrap();
    assert_eq!(r["total"], 1);
    assert_eq!(r["apiKeys"][0]["name"], "fresh");
}
