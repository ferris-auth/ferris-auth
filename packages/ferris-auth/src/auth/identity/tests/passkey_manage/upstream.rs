use super::*;
use tokio::process::Command;

#[tokio::test]
#[ignore = "requires Node and test/reference dependencies at 1.7.32"]
async fn pinned_management() {
    let output = Command::new("node")
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../test/reference"))
        .arg("passkey-management.mjs")
        .output()
        .await
        .unwrap();
    assert!(output.status.success(), "upstream fixture failed");
    let rows: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(rows.len(), 31);

    let (_dir, app, db, cookie) = native::setup().await;
    super::super::passkeys::register(&app, &cookie).await;
    db.execute(
        "UPDATE passkey SET name='Fixture',counter=0,deviceType='singleDevice',backedUp=0",
        (),
    )
    .await
    .unwrap();
    let original = get(&app, &cookie, "/passkey/list-user-passkeys").await;
    let item = &original[0];
    assert!(item["publicKey"].is_string());
    for (index, row) in rows.iter().enumerate() {
        let session = if row["anonymous"] == true {
            ""
        } else {
            &cookie
        };
        let path = format!("/passkey/{}", row["route"].as_str().unwrap());
        let mut input = row["body"].clone();
        let r = if input.is_null() {
            request(&app, Method::GET, &path, session, None).await
        } else {
            if input["id"] == "owner" {
                input["id"] = item["id"].clone();
            }
            post(&app, session, &path, input).await
        };
        assert_eq!(json!(r.status().as_u16()), row["status"], "case {index}");
        let mut result = body(r).await;
        for pointer in ["/0", "/passkey"] {
            if let Some(key) = result.pointer_mut(pointer) {
                for field in ["id", "userId", "createdAt", "publicKey", "credentialID"] {
                    assert_eq!(key[field], item[field], "{field} in case {index}");
                    key.as_object_mut().unwrap().remove(field);
                }
                key["publicKey"] = json!("<redacted>");
                key["credentialID"] = json!("<redacted>");
            }
        }
        assert_eq!(result, row["response"], "case {index}");
        let mut q = db.query("SELECT name FROM passkey", ()).await.unwrap();
        let state = q.next().await.unwrap().map(|r| r.get::<String>(0).unwrap());
        assert_eq!(json!(state), row["state"], "case {index}");
    }
}
