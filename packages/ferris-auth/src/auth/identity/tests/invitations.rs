use super::*;
use crate::{
    adapters::selected,
    plugins::{OrganizationOptions, organization::Organization},
};
const ADD: &str = "/organization/invite-member";
const ACCEPT: &str = "/organization/accept-invitation";
const LIST: &str = "/organization/list-user-invitations";
const CANCEL: &str = "/organization/cancel-invitation";
const MAIL: &str = "reader@example.test";
mod guards;

struct Case {
    _dir: tempfile::TempDir,
    app: Router,
    db: Connection,
    admin: String,
    user: String,
    invite: Value,
}

async fn fixture() -> Case {
    let options = OrganizationOptions {
        teams: true,
        allow_user_to_create_organization: true,
        invitation_limit: 1,
        active_teams: true,
        ..Default::default()
    };
    let (dir, app, db, admin) = native::configured(options).await;
    let me = get(&app, &admin, "/get-session").await;
    let sid = me["session"]["id"].as_str().unwrap();
    let data = json!({"name":"User","email":MAIL,"password":PASSWORD,"data":{"username":"reader"}});
    let out = body(post(&app, &admin, "/admin/create-user", data).await).await;
    let member = json!({"userId":out["user"]["id"],"role":"member"});
    Organization::configured(options)
        .add_member_with(selected(), &db, sid, member)
        .await
        .unwrap();
    let r = post(&app, "", LOGIN, json!({"username":"reader","password":PASSWORD})).await;
    assert_eq!(r.status(), 200);
    let user = r.headers()["set-cookie"]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    let new = json!({"name":"Other","slug":"elsewhere"});
    assert_eq!(
        post(&app, &admin, "/organization/create", new).await.status(),
        200
    );
    let team = get(&app, &admin, "/organization/list-teams").await;
    let invite = json!({"email":"READER@example.test","role":"member","teamId":team[0]["id"]});
    Case {
        _dir: dir,
        app,
        db,
        admin,
        user,
        invite,
    }
}

impl Case {
    async fn issue(&self) -> Value {
        let r = post(&self.app, &self.admin, ADD, self.invite.clone()).await;
        assert_eq!(r.status(), 200);
        let v = body(r).await;
        assert_eq!(v["email"], MAIL);
        assert_eq!(v["teamId"], self.invite["teamId"]);
        json!({"invitationId":v["id"]})
    }
    async fn verify(&self) {
        self.db
            .execute("UPDATE user SET emailVerified=1", ())
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn invitation_recipient() {
    let f = fixture().await;
    let send = |path, v| post(&f.app, &f.user, path, v);
    let req = f.issue().await;
    let bad = send(ACCEPT, req.clone()).await;
    assert_eq!(bad.status(), 403);
    f.verify().await;
    let target = format!(
        "/organization/get-invitation?id={}",
        req["invitationId"].as_str().unwrap()
    );
    let info = get(&f.app, &f.user, &target).await;
    assert_eq!(info["inviterEmail"], "test@example.test");
    assert_eq!(info["organizationSlug"], "elsewhere");
    let accepted = body(send(ACCEPT, req.clone()).await).await;
    assert_eq!(accepted["invitation"]["status"], "accepted");
    assert_eq!(accepted["member"]["organizationId"], info["organizationId"]);
    let mine = get(&f.app, &f.user, "/organization/list-user-teams").await;
    assert_eq!(mine[0]["id"], info["teamId"]);
    let me=get(&f.app,&f.user,"/get-session").await;
    assert_eq!(me["session"]["activeTeamId"],info["teamId"]);
    assert_eq!(send(ACCEPT, req).await.status(), 400);
    assert_eq!(get(&f.app, &f.user, LIST).await, json!([]));
    assert_eq!(send(ADD, f.invite.clone()).await.status(), 403);
}
