use better_auth::native_sqlite::{batches, host_batches};

#[tokio::test]
async fn managed_dates_and_invites_follow_native_ddl() {
    let db = libsql::Builder::new_local(":memory:")
        .build()
        .await
        .unwrap();
    let c = db.connect().unwrap();
    c.execute_batch("PRAGMA foreign_keys=ON").await.unwrap();
    assert_eq!(batches()[0], host_batches()[0]);
    assert!(
        batches()
            .join("")
            .contains("CREATE TRIGGER protect_inviter")
    );
    for batch in host_batches() {
        c.execute_batch(&batch).await.unwrap();
    }
    c.execute_batch(
        "CREATE VIEW human_member AS SELECT * FROM member;
        INSERT INTO user(id,name,email,emailVerified,role,createdAt,updatedAt)
          VALUES('01940000-0000-7000-8000-000000000001','One','one@example.test',0,'user',1,1);
        INSERT INTO organization(id,name,slug,createdAt)
          VALUES('01940000-0000-7000-8000-000000000002','Org','org',1);
        INSERT INTO member(id,organizationId,userId,role,createdAt)
          SELECT u.id,o.id,u.id,'owner',1 FROM user u,organization o;
        INSERT INTO team(id,organizationId,name,memberCount,createdAt)
          SELECT id,id,'Ops',0,1 FROM organization;
        INSERT INTO teamMember(id,teamId,userId) SELECT userId,organizationId,userId FROM member;
        INSERT INTO passkey(id,userId,publicKey,credentialID,counter,deviceType,backedUp)
          SELECT id,id,'fixture','fixture',0,'singleDevice',0 FROM user;
        INSERT INTO invitation(id,organizationId,email,status,expiresAt,createdAt,inviterId)
          SELECT userId,organizationId,'y@example.test','pending',2,1,userId FROM member;",
    )
    .await
    .unwrap();
    for (table, field) in [
        ("team", "updatedAt"),
        ("teamMember", "createdAt"),
        ("passkey", "createdAt"),
    ] {
        let sql = format!("SELECT 1 FROM {table} WHERE {field} IS NULL");
        assert!(
            c.query(&sql, ())
                .await
                .unwrap()
                .next()
                .await
                .unwrap()
                .is_some()
        );
    }
    c.execute(
        "INSERT INTO team(id,organizationId,name,memberCount,createdAt)
        SELECT '01940000-0000-7000-8000-000000000004',id,'ops',0,1 FROM organization",
        (),
    )
    .await
    .unwrap();
    for sql in [
        "UPDATE team SET name='Ops' WHERE name='ops'",
        "INSERT OR IGNORE INTO team(id,organizationId,name,memberCount,createdAt)
         SELECT '01940000-0000-7000-8000-000000000005',id,'Ops',0,1 FROM organization",
        "UPDATE passkey SET counter=4294967296",
        "UPDATE team SET id='wrong'",
        "INSERT INTO teamMember(id,teamId,userId)
            SELECT '01940000-0000-7000-8000-000000000003',teamId,userId FROM teamMember",
    ] {
        assert!(c.execute(sql, ()).await.is_err());
    }
    c.execute("DELETE FROM user", ()).await.unwrap();
    let mut result = c.query("SELECT 1 FROM invitation", ()).await.unwrap();
    assert!(result.next().await.unwrap().is_none());
}
