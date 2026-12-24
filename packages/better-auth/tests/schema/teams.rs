// Exercise the optional Teams plugin without any sign-in plugins.
use super::*;
#[tokio::test]
async fn counts_survive_reopening_the_teams_only_profile() {
    let dir = tempfile::tempdir().unwrap();
    let db = std::sync::Arc::new(
        libsql::Builder::new_local(dir.path().join("teams.db"))
            .build()
            .await
            .unwrap(),
    );
    let p = "core organization teams";
    for _ in 0..2 {
        let (b, c) = profile(p);
        let _router = b.build(db.clone(), c).await.unwrap();
    }
    let c = db.connect().unwrap();
    let new = || uuid::Uuid::now_v7().to_string();
    let (user, org, team) = (new(), new(), new());
    use libsql::params;
    c.execute("INSERT INTO user(id,name,email,createdAt,updatedAt) VALUES(?,'name','test@example.invalid',1,1)", [user.as_str()]).await.unwrap();
    c.execute(
        "INSERT INTO organization(id,name,slug,createdAt) VALUES(?,'test','unit',1)",
        [org.as_str()],
    )
    .await
    .unwrap();
    c.execute(
        "INSERT INTO member(id,userId,organizationId,createdAt) VALUES(?,?,?,1)",
        params![new(), user.clone(), org.clone()],
    )
    .await
    .unwrap();
    c.execute(
        "INSERT INTO team(id,organizationId,name,createdAt,updatedAt) VALUES(?,?,'Group',1,1)",
        params![team.clone(), org],
    )
    .await
    .unwrap();
    c.execute(
        "INSERT INTO teamMember(id,teamId,userId,createdAt) VALUES(?,?,?,1)",
        params![new(), team, user],
    )
    .await
    .unwrap();
    for count in [1, 0] {
        let row = c
            .query("SELECT memberCount FROM team", ())
            .await
            .unwrap()
            .next()
            .await
            .unwrap()
            .unwrap();
        assert_eq!(row.get::<i64>(0).unwrap(), count);
        drop(row);
        if count == 1 {
            c.execute("DELETE FROM teamMember", ()).await.unwrap();
        }
    }
}
