use super::*;
use ferris_auth::{adapters::Adapter, plugins::KeyPolicy};
use sea_orm::{DbBackend, Statement};

pub(super) async fn check(app: &Router, c: &str, db: &Postgres, org: &str) {
    let data = json!({"configId":"user","name":"Expiry lifecycle"});
    let key = send(app, c, "api-key/create", data, 200).await.0;
    let id = key["id"].as_str().unwrap();
    let conn = db.connection().unwrap();
    let changed = conn
        .execute_pg(Statement::from_sql_and_values(
            DbBackend::Postgres,
            r#"UPDATE apikey SET "expiresAt"=1 WHERE id=$1"#,
            [id.into()],
        ))
        .await
        .unwrap();
    assert_eq!(changed, 1);

    let compiler = Adapter::from(SeaOrmAdapter).key_compiler();
    let verify = || {
        KeyPolicy::default().verify_api_key(
            compiler,
            &conn,
            key["key"].as_str().unwrap(),
            "user",
            org,
            "workspace",
            "read",
        )
    };
    assert_eq!(verify().await.unwrap()["error"]["code"], "KEY_EXPIRED");
    assert_eq!(verify().await.unwrap()["error"]["code"], "INVALID_API_KEY");
    let mut rows = conn
        .query_pg(Statement::from_sql_and_values(
            DbBackend::Postgres,
            r#"SELECT (SELECT count(*) FROM apikey WHERE id=$1) +
             (SELECT count(*) FROM key_scope WHERE "keyId"=$1)"#,
            [id.into()],
        ))
        .await
        .unwrap();
    assert_eq!(
        rows.next().await.unwrap().unwrap().get::<i64>(0).unwrap(),
        0
    );
}
