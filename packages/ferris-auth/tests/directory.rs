mod common;
use common::*;

#[tokio::test]
async fn members_paging_filter_and_scoped_role() {
    let f = setup().await;
    let query = |v| call(&f.db, &f.member, "/organization/list-members", v);
    let page = query(json!({"limit":"1","offset":"1","sortBy":"role","sortDirection":"desc"}))
        .await
        .unwrap();
    assert_eq!(page["total"], 3);
    assert_eq!(page["members"][0]["role"], "member");
    assert_eq!(page["members"].as_array().unwrap().len(), 1);
    let page = query(json!({"organizationSlug":"example","filterField":"role","filterValue":"admin"}))
        .await
        .unwrap();
    assert_eq!(page["total"], 1);
    assert_eq!(page["members"][0]["role"], "admin");
    for bad in [
        json!({"organizationSlug":"other"}),
        json!({"limit":"-1"}),
        json!({"sortBy":"password"}),
    ] {
        assert!(query(bad).await.is_err());
    }
    let role = |id| {
        call(
            &f.db,
            &f.owner,
            "/organization/get-active-member-role",
            json!({"userId":id}),
        )
    };
    assert_eq!(role(f.user.clone()).await.unwrap(), json!({"role":"member"}));
    assert_eq!(role(id()).await.unwrap_err().status, 403);
    let slug = call(
        &f.db,
        &f.member,
        "/organization/check-slug",
        json!({"slug":"example"}),
    )
    .await;
    assert_eq!(slug.unwrap_err().code, "ORGANIZATION_SLUG_ALREADY_TAKEN");
}

#[tokio::test]
async fn removal_projects_member_and_revokes_session() {
    for email in [false, true] {
        let f = setup().await;
        let contact = format!("{}@example.invalid", f.user);
        let target = if email { &contact } else { &f.mid };
        let remove = |s| {
            call(
                &f.db,
                s,
                "/organization/remove-member",
                json!({"memberIdOrEmail":target}),
            )
        };
        assert_eq!(remove(&f.member).await.unwrap_err().status, 401);
        let out = remove(&f.admin).await.unwrap();
        let m = &out["member"];
        assert_eq!(m["id"], f.mid);
        assert_eq!(m["createdAt"], "1970-01-01T00:00:00.001Z");
        assert_eq!(m.get("user").is_some(), email);
        if email {
            assert_eq!(m["user"]["email"], contact);
        }
        assert_eq!(remove(&f.member).await.unwrap_err().status, 401);
        assert_eq!(remove(&f.admin).await.unwrap_err().code, "MEMBER_NOT_FOUND");
        assert!(
            call(&f.db, &f.member, "/organization/list", json!({}))
                .await
                .is_err()
        );
    }
}
