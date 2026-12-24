use super::*;

#[tokio::test]
async fn authorized_list_reflects_resource_creation_and_deletion() {
    let svc = service().resource_privileges(|actor, _, _| actor.home);
    let (_dir, db, app) = with_service(svc.clone()).await;
    let agent = Agent(svc, login(&app).await, db);
    let identifier = path("reports");
    let listed = async |expected| {
        let rows = agent.request("GET", "", Value::Null, 200).await;
        assert_eq!(
            rows.as_array()
                .unwrap()
                .iter()
                .filter(|row| row["identifier"] == identifier)
                .count(),
            expected,
        );
    };

    listed(0).await;
    let item = agent
        .request(
            "POST",
            "",
            json!({"identifier": identifier, "name": "Reports", "allowedScopes": ["mcp:read"]}),
            200,
        )
        .await;
    assert_eq!(item["identifier"], identifier);
    listed(1).await;
    agent.request("DELETE", &identifier, Value::Null, 200).await;
    listed(0).await;
}
