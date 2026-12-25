use super::*;
#[tokio::test]
async fn post_requires_exact_form_and_browser_consent() {
    let (_d, _, app) = with_service(service().self_service()).await;
    let cookie = login(&app).await;
    let url = authorize();
    let (path, data) = url.split_once('?').unwrap();
    let invalid = format!("{data}&state=second");
    for body in [
        invalid,
        "{}".into(),
        data.replace("S256", "plain"),
        data.replace("fixture-client", "other"),
    ] {
        send(&app, path, &cookie, "", Some(body)).await.check(400);
    }
    let r = send(&app, path, "", "", Some(data.into())).await;
    assert!(!r.2.contains("name=\"approval\""));
    let r = send(
        &app,
        &format!("{path}?state=ignored"),
        &cookie,
        "",
        Some(data.into()),
    )
    .await;
    r.check(200);
    assert!(!r.1.contains_key("location"));
    let ticket =
        r.2.split_once("name=\"approval\" value=\"")
            .unwrap()
            .1
            .split('"')
            .next()
            .unwrap();
    let approve = Some(format!("approval={ticket}&accept=true"));
    let route = "/api/auth/oauth2/consent";
    send(&app, route, "", "", approve.clone()).await.check(400);
    let approved = send(&app, route, &cookie, "", approve.clone()).await;
    approved.check(303);
    send(&app, route, &cookie, "", approve).await.check(400);
    let redirect =
        auth_oauth_provider::Url::parse(approved.1["location"].to_str().unwrap()).unwrap();
    assert!(redirect.as_str().starts_with(REDIRECT));
    let params = redirect
        .query_pairs()
        .collect::<std::collections::HashMap<_, _>>();
    assert_eq!(params["state"], "fixture");
    exchange(&app, form(&params["code"])).await.check(200);
}

#[tokio::test]
async fn client_display_projects_only_public_fields() {
    let (_d, c, app) = with_service(service().self_service()).await;
    let cookie = login(&app).await;
    let path = format!("/api/auth/oauth2/public-client?client_id={CLIENT}");
    send(&app, &path, "", "", None).await.check(401);
    let other = path.replace(CLIENT, "unknown");
    send(&app, &other, &cookie, "", None).await.check(404);
    c.execute(
        "UPDATE oauthClient SET name='Demo', metadata='private',contacts='[\"info@example.test\"]'",
        (),
    )
    .await
    .unwrap();
    let r = send(&app, &path, &cookie, "", None).await;
    r.check(200);
    assert_eq!(
        r.value(),
        json!({"client_id":CLIENT,"client_name":"Demo","redirect_uris":[],
        "contacts":["info@example.test"]})
    );
    c.execute("UPDATE oauthClient SET disabled=1", ())
        .await
        .unwrap();
    send(&app, &path, &cookie, "", None).await.check(404);
}
