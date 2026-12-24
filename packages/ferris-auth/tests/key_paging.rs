mod common;
use common::*;

#[tokio::test]
async fn paginate_only_the_active_scope() {
    let f = setup().await;
    for (session, name) in [
        (&f.member, "Zulu"),
        (&f.member, "Alpha"),
        (&f.member, "Beta"),
        (&f.owner, "Foreign"),
    ] {
        call(
            &f.db,
            session,
            "/api-key/create",
            json!({"configId":"user","name":name}),
        )
        .await
        .unwrap();
    }
    let list = |body| call(&f.db, &f.member, "/api-key/list", body);
    let page = list(json!({"configId":"user","limit":"1","offset":"1",
        "sortBy":"name","sortDirection":"desc"}))
    .await
    .unwrap();
    assert_eq!(page["total"], 3);
    assert_eq!(page["offset"], 1);
    assert_eq!(page["limit"], 1);
    assert_eq!(page["apiKeys"].as_array().unwrap().len(), 1);
    assert_eq!(page["apiKeys"][0]["name"], "Beta");
    assert!(page["apiKeys"][0].get("key").is_none());
    for body in [
        json!({"configId":"user","limit":0}),
        json!({"configId":"user","offset":"99"}),
    ] {
        let out = list(body).await.unwrap();
        assert_eq!(out["apiKeys"], json!([]));
        assert_eq!(out["total"], 3);
    }
    let all = list(json!({"configId":"user"})).await.unwrap();
    assert_eq!(all["apiKeys"].as_array().unwrap().len(), 3);
    assert!(all.get("limit").is_none());
    assert!(all.get("offset").is_none());
    let remaining = list(json!({"configId":"user","offset":1,"sortBy":"name"}))
        .await
        .unwrap();
    let names = remaining["apiKeys"]
        .as_array()
        .unwrap()
        .iter()
        .map(|k| k["name"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(names, ["Beta", "Zulu"]);
    for body in [
        json!({"configId":"user","limit":"-2"}),
        json!({"configId":"user","offset":"1.5"}),
        json!({"configId":"user","sortBy":"key"}),
        json!({"configId":"user","sortDirection":"sideways"}),
        json!({"configId":"user","organizationId":"foreign"}),
    ] {
        assert!(list(body).await.is_err());
    }
}
