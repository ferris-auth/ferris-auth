use super::*;
mod default_role;
const PATH: &str = "/admin/create-user";
const PASS: &str = "example test password for fixture";
fn input() -> Value {
    json!({"name":"Reader","email":"READER@example.test","password":PASS,"data":{"username":"ReaDer"}})
}

#[tokio::test]
async fn create_is_opt_in_and_rechecks_role() {
    for (enabled, status) in [(false, 404), (true, 403)] {
        let f = Fixture::init(enabled).await;
        let r = request(&f.app, Method::POST, PATH, "", Some(input())).await;
        assert_eq!(r.status(), if enabled { 401 } else { 404 });
        f.db.execute("UPDATE user SET role='admin' WHERE username='chief'", ())
            .await
            .unwrap();
        let r = request(&f.app, Method::POST, PATH, &f.cookie, Some(input())).await;
        assert_eq!(r.status(), status);
    }
}

#[tokio::test]
async fn create_has_no_implicit_membership_or_sign_in() {
    let f = Fixture::init(true).await;
    let send = |v| request(&f.app, Method::POST, PATH, &f.cookie, Some(v));
    for field in ["role", "id", "banned", "emailVerified"] {
        let mut v = input();
        v["data"][field] = json!("virtual");
        assert!(!send(v).await.status().is_success());
    }
    let mut v = input();
    v["data"]["username"] = json!("bad user");
    assert_eq!(body(send(v).await).await["code"], "INVALID_USERNAME");
    let created = send(input()).await;
    assert_eq!(created.status(), 200);
    assert!(created.headers().get("set-cookie").is_none());
    let object = body(created).await;
    let user = &object["user"];
    assert_eq!(user["email"], "reader@example.test");
    assert_eq!(user["role"], "user");
    assert_eq!(user["username"], "reader");
    assert_eq!(user["displayUsername"], "ReaDer");
    assert!(!object.to_string().contains(PASS));
    let uid = user["id"].as_str().unwrap();
    assert_eq!(Uuid::parse_str(uid).unwrap().get_version_num(), 7);
    let row =
        f.db.query(
            "SELECT password,(SELECT count(*) FROM member WHERE userId=?1) FROM account WHERE userId=?1",
            [uid],
        )
        .await
        .unwrap()
        .next()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(row.get::<i64>(1).unwrap(), 0);
    assert!(auth::credentials::verify_password(
        PASS,
        Some(&row.get::<String>(0).unwrap())
    ));
    drop(row);
    let dup = body(send(input()).await).await;
    assert_eq!(dup["code"], "USER_ALREADY_EXISTS_USE_ANOTHER_EMAIL");
    let mut other = input();
    other["email"] = json!("different@example.test");
    assert_eq!(body(send(other).await).await["code"], "USERNAME_IS_ALREADY_TAKEN");
}
#[tokio::test]
async fn ignored_credentials_roll_back_user() {
    let f = Fixture::init(true).await;
    f.db.execute(
        "CREATE TRIGGER skip BEFORE INSERT ON account BEGIN SELECT RAISE(IGNORE); END",
        (),
    )
    .await
    .unwrap();
    let res = request(&f.app, Method::POST, PATH, &f.cookie, Some(input())).await;
    assert_eq!(res.status(), 500);
    assert_eq!(f.fetch(LIST, 200).await["total"], 4);
}
