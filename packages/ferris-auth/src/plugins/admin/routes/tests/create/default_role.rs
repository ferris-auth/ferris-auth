use super::*;
use axum::Extension;

fn payload(name: &str) -> Value {
    json!({"name":"Synthetic","email":format!("{name}@example.test"),"data":{"username":name}})
}

#[tokio::test]
async fn configured_default_role_applies_only_to_omitted_roles() {
    let f = Fixture::init(true).await;
    let configured = f.app.clone().layer(Extension(AdminDefaultRole::Admin));
    for (router, name, explicit, expected) in [
        (&f.app, "fixture.default", false, "user"),
        (&configured, "fixture.admin", false, "admin"),
        (&configured, "fixture.explicit", true, "user"),
    ] {
        let mut v = payload(name);
        if explicit {
            v["role"] = json!("user");
        }
        let reply = request(router, Method::POST, PATH, &f.cookie, Some(v)).await;
        assert_eq!(reply.status(), 200);
        assert!(!reply.headers().contains_key("set-cookie"));
        let object = body(reply).await;
        assert_eq!(object["user"]["role"], expected);
        assert_eq!(object["user"]["username"], name);
        let id = object["user"]["id"].as_str().unwrap();
        let row =
            f.db.query(
                "SELECT role,(SELECT count(*) FROM account WHERE userId=?1),
             (SELECT count(*) FROM member WHERE userId=?1) FROM user WHERE id=?1",
                [id],
            )
            .await
            .unwrap()
            .next()
            .await
            .unwrap()
            .unwrap();
        assert_eq!(row.get::<String>(0).unwrap(), expected);
        assert_eq!(row.get::<i64>(1).unwrap(), 0);
        assert_eq!(row.get::<i64>(2).unwrap(), 0);
    }

    f.db.execute("UPDATE user SET role='admin' WHERE username='chief'", ())
        .await
        .unwrap();
    let reply = request(
        &configured,
        Method::POST,
        PATH,
        &f.cookie,
        Some(payload("fixture.denied")),
    )
    .await;
    assert_eq!(reply.status(), 403);
    assert_eq!(
        body(reply).await["code"],
        "YOU_ARE_NOT_ALLOWED_TO_CREATE_USERS"
    );
    let row =
        f.db.query(
            "SELECT count(*) FROM user WHERE username='fixture.denied'",
            (),
        )
        .await
        .unwrap()
        .next()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(row.get::<i64>(0).unwrap(), 0);
}
