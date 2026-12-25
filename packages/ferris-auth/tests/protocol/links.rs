use super::*;

#[tokio::test]
async fn link_and_resource_revisions_invalidate_authority() {
    let svc = service()
        .resource_privileges(|_, action, _| !matches!(action, ResourceAction::Link("blocked")));
    let (_d, c, app) = with_service(svc.clone()).await;
    let cookie = login(&app).await;
    let agent = Agent(svc, cookie.clone(), c.clone());
    let p = path("mcp");
    let link = format!("{p}/clients/{CLIENT}");
    let post = async |target: &str, code| agent.request("POST", target, json!({}), code).await;
    let stale = issue(&app, &cookie).await;
    post(&format!("{p}/clients/blocked"), 401).await;
    post(&format!("{p}/clients/unknown"), 404).await;
    assert_eq!(
        post(&link, 200).await,
        json!({"linked":true,"alreadyLinked":true})
    );
    call(&app, &stale, 200).await;
    for _ in 0..2 {
        let v = agent.request("DELETE", &link, Value::Null, 200).await;
        assert_eq!(v, json!({"unlinked":true}));
    }
    call(&app, &stale, 401).await;
    assert_eq!(post(&link, 200).await, json!({"linked":true}));
    call(&app, &stale, 401).await;
    let raw = issue(&app, &cookie).await;
    call(&app, &raw, 200).await;
    let code = consent(&app, &cookie, true).await;
    for disabled in [true, false] {
        agent
            .request("PATCH", &p, json!({"disabled":disabled}), 200)
            .await;
        call(&app, &raw, 401).await;
    }
    exchange(&app, form(&code)).await.check(400);
    let fresh = issue(&app, &cookie).await;
    call(&app, &fresh, 200).await;
    c.execute("DELETE FROM member", ()).await.unwrap();
    agent.request("DELETE", &link, Value::Null, 401).await;
}

#[tokio::test]
async fn no_grant_by_default() {
    let (_d, _, app) = local().await;
    let cookie = login(&app).await;
    assert_eq!(send(&app, BASE, &cookie, "", None).await.0, 404);
    let svc = service().resource_privileges(|_, _, _| false);
    let (_d, c, app) = with_service(svc.clone()).await;
    let cookie = login(&app).await;
    call(&app, &issue(&app, &cookie).await, 200).await;
    Agent(svc, cookie, c)
        .request("GET", "", Value::Null, 401)
        .await;
}
