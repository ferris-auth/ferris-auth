use super::*;

const ACTIVE: &str = "/organization/set-active";

#[tokio::test]
async fn switch_requires_current_membership() {
    let (_dir, app, db, cookie) = native::setup().await;
    let me = get(&app, &cookie, "/get-session").await;
    let user = me["user"]["id"].as_str().unwrap();
    let home = &me["session"]["activeOrganizationId"];
    let other = id();
    db.execute(
        "INSERT INTO organization(id,name,slug,createdAt) VALUES(?,'Example','second',1)",
        [other.as_str()],
    )
    .await
    .unwrap();
    let change = |v| post(&app, &cookie, ACTIVE, v);
    let second = json!({"organizationId":other});
    assert_eq!(change(second.clone()).await.status(), 403);
    assert_eq!(change(json!({"organizationId":null})).await.status(), 400);
    let member = id();
    db.execute(
        "INSERT INTO member(id,userId,organizationId,role,createdAt) VALUES(?,?,?,'member',1)",
        params![member.as_str(), user, other.as_str()],
    )
    .await
    .unwrap();
    let service = crate::plugins::organization::Organization { teams: true };
    let conflict = json!({"organizationId":other,"organizationSlug":"home"});
    let sid = me["session"]["id"].as_str().unwrap();
    let denied = service
        .call_with(
            crate::adapters::selected(),
            &db,
            sid,
            ACTIVE,
            conflict.clone(),
        )
        .await
        .unwrap_err();
    assert_eq!(denied.status, 403);
    let result = change(conflict).await;
    assert_eq!(result.status(), 200);
    assert_eq!(body(result).await["id"], other);
    for input in [
        json!({}),
        json!({"organizationId":"","organizationSlug":""}),
    ] {
        let current = change(input).await;
        assert_eq!(current.status(), 200);
        assert_eq!(body(current).await["id"], other);
    }
    let clear = change(json!({"organizationId":null,"organizationSlug":"home"})).await;
    assert_eq!(clear.status(), 400);
    let result = body(change(json!({"organizationSlug":"second"})).await).await;
    assert_eq!(result["id"], other);
    let active = get(&app, &cookie, "/get-session").await;
    assert_eq!(active["session"]["activeOrganizationId"], other);
    assert_eq!(active["session"]["id"], me["session"]["id"]);
    let role = get(&app, &cookie, "/organization/get-active-member-role").await;
    assert_eq!(role["role"], "member");
    let deny = post(
        &app,
        &cookie,
        "/organization/create-team",
        json!({"name":"No"}),
    )
    .await;
    assert_eq!(deny.status(), 403);
    assert_eq!(
        body(deny).await,
        json!({
            "code": "YOU_ARE_NOT_ALLOWED_TO_CREATE_TEAMS_IN_THIS_ORGANIZATION",
            "message": "You are not allowed to create teams in this organization"
        })
    );
    let result = body(change(json!({"organizationId":home})).await).await;
    assert_eq!(result["id"], *home);
    db.execute("DELETE FROM member WHERE id=?", [member])
        .await
        .unwrap();
    let no_fallback = json!({"organizationId":other,"organizationSlug":"home"});
    assert_eq!(change(no_fallback).await.status(), 403);
    assert_eq!(change(second).await.status(), 403);
    assert_eq!(
        get(&app, &cookie, "/get-session").await["session"]["activeOrganizationId"],
        *home
    );
}
