mod common;
use common::*;
const CURRENT: &str = "/organization/get-active-member";
const ROLE: &str = "/organization/update-member-role";
const LEAVE: &str = "/organization/leave";

#[tokio::test]
async fn exit_revokes_only_the_departing_membership() {
    let f = setup().await;
    let leave = |s, data| call(&f.db, s, LEAVE, data);
    let org = json!({"organizationId":f.org});
    assert!(leave(&f.member, json!({"organizationId":id()})).await.is_err());
    assert!(leave(&f.owner, org.clone()).await.is_err());
    let result = leave(&f.member, org.clone()).await.unwrap();
    assert_eq!(result["id"], f.mid);
    assert_eq!(result["userId"], f.user);
    assert_eq!(leave(&f.member, org).await.unwrap_err().status, 401);
    assert!(call(&f.db, &f.owner, CURRENT, json!({})).await.is_ok());
}

#[tokio::test]
async fn transfer_requires_current_owner_and_revokes_stale_sessions() {
    let f = setup().await;
    let change = |s, p| call(&f.db, s, ROLE, p);
    let me = call(&f.db, &f.owner, CURRENT, json!({})).await.unwrap();
    let step_down = json!({"memberId":me["id"],"role":"member"});
    let own = json!({"memberId":f.mid,"role":["owner"]});
    assert_eq!(change(&f.member, own.clone()).await.unwrap_err().status, 403);
    assert_eq!(change(&f.admin, own.clone()).await.unwrap_err().status, 403);
    assert_eq!(change(&f.admin, step_down.clone()).await.unwrap_err().status, 403);
    assert_eq!(change(&f.owner, step_down.clone()).await.unwrap_err().status, 400);
    let multi = json!({"memberId":f.mid,"role":["member","admin"]});
    assert_eq!(change(&f.owner, multi).await.unwrap_err().status, 400);
    let other = json!({"memberId":f.mid,"role":"admin","organizationId":id()});
    assert_eq!(change(&f.owner, other).await.unwrap_err().status, 403);
    let result = change(&f.owner, own).await.unwrap();
    assert_eq!(result["role"], "owner");
    assert_eq!(result["id"], f.mid);
    assert_eq!(
        call(&f.db, &f.member, CURRENT, json!({}))
            .await
            .unwrap_err()
            .status,
        401
    );
    assert_eq!(change(&f.owner, step_down).await.unwrap()["role"], "member");
    assert_eq!(
        call(&f.db, &f.owner, CURRENT, json!({}))
            .await
            .unwrap_err()
            .status,
        401
    );
}

#[tokio::test]
async fn virtual_cannot_be_promoted() {
    let f = setup().await;
    f.db.execute("UPDATE user SET role='virtual' WHERE id=?", [f.user.as_str()])
        .await
        .unwrap();
    let input = json!({"memberId":f.mid,"role":"admin"});
    assert_eq!(call(&f.db, &f.owner, ROLE, input).await.unwrap_err().status, 403);
}
