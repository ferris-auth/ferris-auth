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

pub(super) async fn prepare_seats(
    app: &Router,
    owner: &str,
    owner_id: &Value,
    member: &Value,
) -> (Value, Value) {
    let created = post(
        app,
        owner,
        "/organization/create-team",
        json!({"name":"Advisory"}),
    )
    .await;
    assert_eq!(created.status(), 200);
    let team = body(created).await["id"].clone();
    let seat = json!({"teamId":team,"userId":member});
    for input in [json!({"teamId":team,"userId":owner_id}), seat.clone()] {
        assert_eq!(
            post(app, owner, "/organization/add-team-member", input)
                .await
                .status(),
            200
        );
    }
    (team, seat)
}
