use super::*;

pub(super) async fn assert_scope_denied(app: &Router, jar: &str, team: &Value, target: Value) {
    for path in [
        LIST.to_owned(),
        format!("{LIST}?teamId={}", team.as_str().unwrap()),
    ] {
        let denied = request(app, Method::GET, &path, jar, None).await;
        assert_eq!(denied.status(), 400);
        assert_eq!(
            body(denied).await["code"],
            "USER_IS_NOT_A_MEMBER_OF_THE_TEAM"
        );
    }
    for data in [json!({}), json!({"teamId":""}), target] {
        let denied = post(app, jar, SET, data).await;
        assert_eq!(denied.status(), 403);
        assert_eq!(
            body(denied).await["code"],
            "USER_IS_NOT_A_MEMBER_OF_THE_TEAM"
        );
    }
}
