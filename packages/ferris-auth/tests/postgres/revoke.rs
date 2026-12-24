use super::*;
use sea_orm::{DbBackend, Statement};
use sha2::{Digest, Sha256};

pub async fn membership(app: &Router, c: &str, db: &Postgres, team: &Value) {
    let me = send(app, c, "get-session", Value::Null, 200).await.0;
    let id = &me["user"]["id"];
    let body = json!({"teamId":team["id"],"userId":id});
    let expected = URL_SAFE_NO_PAD.encode(Sha256::digest(json!([team["id"], id]).to_string()));
    for (action, count) in [("add", 1), ("add", 1), ("remove", 0)] {
        let path = format!("organization/{action}-team-member");
        let (answer, _) = send(app, c, &path, body.clone(), 200).await;
        assert!(answer.get("membershipKey").is_none());
        let q = r#"SELECT "memberCount","membershipKey" FROM team LEFT JOIN "teamMember" ON "teamId"=team.id"#;
        let mut rows = db
            .connection()
            .unwrap()
            .query_pg(Statement::from_string(DbBackend::Postgres, q))
            .await
            .unwrap();
        let r = rows.next().await.unwrap().unwrap();
        assert_eq!(r.get::<i64>(0).unwrap(), count);
        assert_eq!(
            r.get::<Option<String>>(1).unwrap(),
            (count == 1).then(|| expected.clone())
        );
        assert!(rows.next().await.unwrap().is_none());
    }
}

pub async fn check(app: &Router, c: &str, db: &Postgres) {
    let login = "sign-in/username";
    let (_, other) = send(
        app,
        "",
        login,
        json!({"username":"fixture","password":PASSWORD}),
        200,
    )
    .await;
    let next = "another synthetic test passphrase";
    for (current, new) in [(PASSWORD, next), (next, PASSWORD)] {
        send(
            app,
            c,
            "change-password",
            json!({"currentPassword":current,"newPassword":new}),
            204,
        )
        .await;
        assert!(
            send(app, &other, "get-session", Value::Null, 200)
                .await
                .0
                .is_null()
        );
    }
    let old = super::factors::check(app, c).await;
    assert!(
        !send(app, &old, "get-session", Value::Null, 200)
            .await
            .0
            .is_null()
    );
    let sql = Statement::from_string(DbBackend::Postgres, "DELETE FROM member");
    assert_eq!(db.connection().unwrap().execute_pg(sql).await.unwrap(), 1);
    assert!(
        send(app, &old, "get-session", Value::Null, 200)
            .await
            .0
            .is_null()
    );
    send(app, &old, "admin/list-users", Value::Null, 401).await;
}
