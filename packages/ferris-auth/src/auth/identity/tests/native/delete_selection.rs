use super::*;

const ACTIVE: &str = "/organization/set-active";
const DELETE: &str = "/organization/delete";
const SESSION: &str = "/get-session";

fn options() -> OrganizationOptions {
    OrganizationOptions {
        teams: true,
        allow_user_to_create_organization: true,
        disable_organization_deletion: false,
        ..Default::default()
    }
}

async fn created(app: &Router, jar: &str, slug: &str) -> Value {
    let r = post(
        app,
        jar,
        "/organization/create",
        json!({"name":slug,"slug":slug}),
    )
    .await;
    assert_eq!(r.status(), 200);
    body(r).await["id"].clone()
}

async fn sign_in(app: &Router, user: &str) -> String {
    let r = post(app, "", LOGIN, json!({"username":user,"password":PASSWORD})).await;
    assert_eq!(r.status(), 200);
    r.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned()
}

#[tokio::test]
async fn deleting_active_organization_preserves_only_the_eligible_nullable_caller() {
    for nullable in [true, false] {
        let (_dir, app, db, first) = fixtures::install_fixture(options(), nullable).await;
        let home = get(&app, &first, SESSION).await["session"]["activeOrganizationId"].clone();
        let target = created(&app, &first, "secondary").await;
        let other = sign_in(&app, "fixture").await;
        let unrelated = sign_in(&app, "fixture").await;
        assert_eq!(
            post(&app, &other, ACTIVE, json!({"organizationId":target}))
                .await
                .status(),
            200
        );
        let before = get(&app, &first, SESSION).await;
        let before = &before["session"];
        let other_before = get(&app, &other, SESSION).await;
        let user = before["userId"].as_str().unwrap();

        let denied = post(&app, &unrelated, DELETE, json!({"organizationId":home})).await;
        assert_eq!(denied.status(), 403);
        assert_eq!(
            get(&app, &unrelated, SESSION).await["session"]["activeOrganizationId"],
            home
        );
        let foreign = post(&app, &unrelated, DELETE, json!({"organizationId":target})).await;
        assert_eq!(foreign.status(), 403);

        let unrelated_before = get(&app, &unrelated, SESSION).await;
        db.execute("UPDATE user SET twoFactorEnabled=1 WHERE id=?", [user])
            .await
            .unwrap();
        // Synthetic proofs for three sessions let the normal eligibility checks continue.
        for value in [
            before,
            &other_before["session"],
            &unrelated_before["session"],
        ] {
            let id = value["id"].as_str().unwrap();
            db.execute(
                "INSERT INTO factor_session(sessionId,userId) VALUES(?,?)",
                [id, user],
            )
            .await
            .unwrap();
        }

        let result = post(&app, &first, DELETE, json!({"organizationId":target})).await;
        assert_eq!(result.status(), 200);
        assert!(!result.headers().contains_key("set-cookie"));
        assert_eq!(body(result).await["id"], target);
        let after = get(&app, &first, SESSION).await;
        if nullable {
            assert_eq!(after["session"]["id"], before["id"]);
            assert_eq!(after["session"]["expiresAt"], before["expiresAt"]);
            assert!(after["session"]["activeOrganizationId"].is_null());
            assert!(after["session"]["activeTeamId"].is_null());
            let orgs = get(&app, &first, "/organization/list").await;
            assert_eq!(orgs.as_array().unwrap().len(), 1);
            assert_eq!(orgs[0]["id"], home);
        } else {
            assert!(after.is_null());
        }
        assert!(get(&app, &other, SESSION).await.is_null());
        assert_eq!(
            get(&app, &unrelated, SESSION).await["session"],
            unrelated_before["session"]
        );
    }
}

#[path = "delete_last_seat.rs"]
mod last_seat;
