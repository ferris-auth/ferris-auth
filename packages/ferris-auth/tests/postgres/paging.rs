use super::*;

pub(super) async fn check(app: &Router, cookie: &str) {
    let mut created = Vec::new();
    for name in ["Alpha", "Zulu"] {
        let input = json!({"configId":"user","name":name});
        let k = send(app, cookie, "api-key/create", input, 200).await.0;
        created.push(k["id"].clone());
    }
    let route = "api-key/list?configId=user&sortBy=name&sortDirection=desc&limit=1&offset=1";
    let page = send(app, cookie, route, Value::Null, 200).await.0;
    assert_eq!(page["total"], 2);
    assert_eq!(page["apiKeys"].as_array().unwrap().len(), 1);
    assert_eq!(page["apiKeys"][0]["name"], "Alpha");
    assert!(page["apiKeys"][0].get("key").is_none());
    for id in created {
        send(
            app,
            cookie,
            "api-key/delete",
            json!({"configId":"user","keyId":id}),
            200,
        )
        .await;
    }
}
