use super::*;

#[tokio::test]
async fn active_team_tenant() {
    let (_dir, app, db, jar) = setup_active().await;
    let send = |p, b| post(&app, &jar, p, b);
    let session = || get(&app, &jar, SESSION);
    let home = session().await["session"]["activeOrganizationId"].clone();
    let new = json!({"name":"Second","slug":"second"});
    assert_eq!(send("/organization/create", new).await.status(), 200);
    let next = session().await;
    let selected = &next["session"]["activeTeamId"];
    assert!(selected.is_string());
    let name = json!({"teamId":selected,"data":{"name":"Retitled"}});
    let result = body(send("/organization/update-team", name).await).await;
    assert_eq!(result["name"], "Retitled");
    let change = json!({"organizationId":home});
    assert_eq!(send("/organization/set-active", change).await.status(), 200);
    let restored = session().await;
    assert_eq!(restored["session"]["activeOrganizationId"], home);
    assert!(restored["session"]["activeTeamId"].is_null());
    assert_eq!(send(SET, json!({"teamId":selected})).await.status(), 400);
    db.execute("UPDATE session SET activeTeamId=?", [selected.as_str().unwrap()])
        .await
        .unwrap();
    assert!(session().await.is_null());
}
