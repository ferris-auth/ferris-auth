use super::*;
#[tokio::test]
async fn invitation_status_guards() {
    let f = fixture().await;
    f.verify().await;
    let admin = |p, v| post(&f.app, &f.admin, p, v);
    let user = |p, v| post(&f.app, &f.user, p, v);
    let req = f.issue().await;
    let dupe = admin(ADD, f.invite.clone()).await;
    assert_eq!(
        body(dupe).await["code"],
        "USER_IS_ALREADY_INVITED_TO_THIS_ORGANIZATION"
    );
    let mut resend = f.invite.clone();
    resend["resend"] = json!(true);
    resend["role"] = json!("owner");
    let same = body(admin(ADD, resend).await).await;
    assert_eq!(same["role"], "member");
    assert_eq!(same["id"], req["invitationId"]);
    let limit = admin(ADD, json!({"email":"other@example.test","role":"member"})).await;
    assert_eq!(body(limit).await["code"], "INVITATION_LIMIT_REACHED");
    let inbox = get(&f.app, &f.user, LIST).await;
    assert_eq!(inbox[0]["organizationName"], "Other");
    let lookup = "/organization/list-user-invitations?email=other@example.test";
    assert_eq!(
        request(&f.app, Method::GET, lookup, &f.user, None).await.status(),
        400
    );
    assert_eq!(admin(ACCEPT, req.clone()).await.status(), 403);
    assert_eq!(user(CANCEL, req.clone()).await.status(), 403);
    assert_eq!(body(admin(CANCEL, req.clone()).await).await["status"], "canceled");
    assert_eq!(user(ACCEPT, req).await.status(), 400);
    let req = f.issue().await;
    let reject = "/organization/reject-invitation";
    let answer = body(user(reject, req.clone()).await).await;
    assert_eq!(answer["invitation"]["status"], "rejected");
    assert!(answer["member"].is_null());
    assert_eq!(user(ACCEPT, req).await.status(), 400);
}

#[tokio::test]
async fn invitation_rollback() {
    let f = fixture().await;
    f.verify().await;
    let accept = |v| post(&f.app, &f.user, ACCEPT, v);
    let req = f.issue().await;
    f.db.execute("UPDATE invitation SET expiresAt=2", ())
        .await
        .unwrap();
    assert_eq!(accept(req).await.status(), 400);
    let req = f.issue().await;
    f.db.execute_batch("CREATE TRIGGER skip_seat BEFORE INSERT ON teamMember BEGIN SELECT RAISE(IGNORE); END;")
        .await
        .unwrap();
    assert_eq!(accept(req.clone()).await.status(), 500);
    assert_eq!(get(&f.app, &f.user, LIST).await[0]["id"], req["invitationId"]);
    assert_eq!(
        get(&f.app, &f.user, "/organization/list")
            .await
            .as_array()
            .unwrap()
            .len(),
        1
    );
    f.db.execute_batch("DROP TRIGGER skip_seat;
        UPDATE member SET role='member' WHERE organizationId=(SELECT id FROM organization WHERE slug='elsewhere')").await.unwrap();
    let deny = body(accept(req).await).await;
    assert_eq!(deny["code"], "INVITER_IS_NO_LONGER_A_MEMBER_OF_THE_ORGANIZATION");
}
