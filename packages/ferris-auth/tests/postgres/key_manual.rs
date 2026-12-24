use super::*;
use sea_orm::{DbBackend, Statement};

pub(super) async fn check(app: &Router, cookie: &str, db: &Postgres) {
    let input = json!({"configId":"user","name":"Manual fixture"});
    let key = send(app, cookie, "api-key/create", input, 200).await.0;
    let id = key["id"].as_str().unwrap();
    let change = |enabled| json!({"configId":"user","keyId":id,"enabled":enabled});
    let update = "api-key/update";
    assert_eq!(
        send(app, cookie, update, change(false), 200).await.0["enabled"],
        false
    );
    let rename = json!({"configId":"user","keyId":id,"name":"Renamed"});
    assert_eq!(
        send(app, cookie, update, rename, 200).await.0["name"],
        "Renamed"
    );
    let restored = send(app, cookie, update, change(true), 200).await.0;
    assert_eq!(restored["enabled"], true);
    assert!(restored.get("key").is_none());

    send(app, cookie, update, change(false), 200).await;
    let conn = db.connection().unwrap();
    let changed = conn
        .execute_pg(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "UPDATE apikey SET enabled=false WHERE id=$1",
            [id.into()],
        ))
        .await
        .unwrap();
    assert_eq!(changed, 1);
    send(app, cookie, update, change(true), 400).await;
    send(app, cookie, update, change(false), 200).await;
    send(app, cookie, update, change(true), 400).await;
    send(
        app,
        cookie,
        "api-key/delete",
        json!({"configId":"user","keyId":id}),
        200,
    )
    .await;
}
