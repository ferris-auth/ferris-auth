use super::*;

pub(super) async fn projection(app: &Router, jar: &str, target: &str, a_id: &str, b_id: &str) {
    for uri in [
        target.to_owned(),
        format!("{FULL}?organizationSlug=first"),
        format!("{FULL}?organizationId={b_id}&organizationSlug=first"),
    ] {
        let read = get(app, jar, &uri).await;
        assert_eq!(read["id"], a_id);
        assert_eq!(read["invitations"].as_array().unwrap().len(), 1);
        assert_eq!(read["invitations"][0]["email"], "first-invite@example.test");
        for list in ["members", "teams", "invitations"] {
            assert!(
                read[list]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|row| row["organizationId"] == a_id)
            );
        }
        assert_eq!(read["teams"][0]["memberCount"], 1);
        assert_eq!(read["teams"][0].get("updatedAt"), Some(&Value::Null));
        assert_eq!(
            get(app, jar, SESSION).await["session"]["activeOrganizationId"],
            b_id
        );
    }
}
