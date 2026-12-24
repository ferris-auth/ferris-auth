mod common;
use common::*;

#[tokio::test]
async fn list_teams_and_seats_with_absent_dates() {
    let f = setup().await;
    let db = &f.db;
    db.execute_batch("UPDATE team SET updatedAt=NULL; UPDATE teamMember SET createdAt=NULL;")
        .await
        .unwrap();
    let teams = call(db, &f.owner, "/organization/list-teams", json!({}))
        .await
        .unwrap();
    assert_eq!(teams[0].get("updatedAt"), Some(&json!(null)));
    let seats = call(
        db,
        &f.owner,
        "/organization/list-team-members",
        json!({"teamId":teams[0]["id"]}),
    )
    .await
    .unwrap();
    assert_eq!(seats[0].get("createdAt"), Some(&json!(null)));
}
