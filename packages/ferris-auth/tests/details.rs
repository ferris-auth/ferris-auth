mod common;
use common::*;
const FULL: &str = "/organization/get-full-organization";
const DETAIL: &str = "/organization/get-organization";
const LIST: &str = "/organization/list-invitations";
const CHECK: &str = "/organization/has-permission";

#[tokio::test]
async fn authoritative_organization_role() {
    let f = setup().await;
    for (session, delete, edit) in [
        (&f.owner, true, true),
        (&f.admin, false, true),
        (&f.member, false, false),
    ] {
        for (request, expected) in [
            (json!({"organization":["delete"]}), delete),
            (json!({"invitation":["create"],"team":["update"]}), edit),
            (json!({"ac":["read"]}), true),
            (json!({"member":["unknown"]}), false),
        ] {
            let input = json!({"permissions":request,"role":"owner"});
            let answer = call(&f.db, session, CHECK, input).await.unwrap();
            assert_eq!(answer, json!({"error":null,"success":expected}));
        }
    }
    f.db.execute("DELETE FROM member WHERE id=?", [f.mid.as_str()])
        .await
        .unwrap();
    for path in [CHECK, DETAIL, FULL, LIST] {
        assert!(call(&f.db, &f.member, path, json!({})).await.is_err());
    }
}

#[tokio::test]
async fn filter_owner_invitations_and_require_the_active_tenant() {
    let f = setup().await;
    if std::env::var_os("AUTH_RUST_SRC").is_none() {
        // The small key and team fixture omits invitations. Use the real Teams DDL.
        let sql=include_str!("../src/plugins/organization/models.sql");
        let (invite,_) = sql.split_once("CREATE TABLE organization(").unwrap();
        f.db.execute_batch(invite).await.unwrap();
    }
    for role in ["owner", "member"] {
        f.db.execute(
            "INSERT INTO invitation(id,email,role,status,organizationId,inviterId,createdAt,expiresAt)
        VALUES(?,?,?,'pending',?,?,1,9999999999999)",
            params![
                id(),
                format!("{role}@example.invalid"),
                role,
                f.org.as_str(),
                f.user.as_str()
            ],
        )
        .await
        .unwrap();
    }
    for (session, count) in [(&f.owner, 2), (&f.admin, 1), (&f.member, 0)] {
        let list = call(&f.db, session, LIST, json!({})).await;
        let full = call(&f.db, session, FULL, json!({"membersLimit":"2"}))
            .await
            .unwrap();
        assert_eq!(full["id"], f.org);
        assert_eq!(full["members"].as_array().unwrap().len(), 2);
        assert_eq!(full["teams"].as_array().unwrap().len(), 1);
        let inv = &full["invitations"];
        assert_eq!(inv.as_array().unwrap().len(), count);
        if count == 1 {
            assert_eq!(inv[0]["role"], "member");
        }
        if count == 0 {
            assert_eq!(list.unwrap_err().status, 403);
        } else {
            assert_eq!(&list.unwrap(), inv);
        }
        for path in [DETAIL, FULL, LIST, CHECK] {
            assert!(
                call(&f.db, session, path, json!({"organizationId":id()}))
                    .await
                    .is_err()
            );
        }
    }
    let detail = call(&f.db, &f.owner, DETAIL, json!({"organizationSlug":"example"}))
        .await
        .unwrap();
    assert!(detail.get("members").is_none() && detail.get("invitations").is_none());
    assert!(
        call(&f.db, &f.owner, FULL, json!({"membersLimit":"x"}))
            .await
            .is_err()
    );
}
