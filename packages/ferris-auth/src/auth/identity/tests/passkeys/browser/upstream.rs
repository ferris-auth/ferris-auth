//! Install the pinned test/reference packages first, then run with --ignored.
use super::*;
use std::process::Stdio;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines},
    process::{ChildStdin, ChildStdout, Command},
};

async fn read_line(lines: &mut Lines<BufReader<ChildStdout>>) -> Value {
    serde_json::from_str(&lines.next_line().await.unwrap().unwrap()).unwrap()
}

async fn send_line(input: &mut ChildStdin, value: &Value) {
    input
        .write_all(format!("{value}\n").as_bytes())
        .await
        .unwrap();
}

#[tokio::test]
#[ignore = "requires Node and test/reference dependencies at 1.7.32"]
async fn pinned_better_auth() {
    let mut node = Command::new("node")
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../test/reference"))
        .arg("passkey-ceremonies.mjs")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(node.stdout.take().unwrap()).lines();
    let mut input = node.stdin.take().unwrap();
    let mut key = SoftPasskey::new(true);
    let create_js = read_line(&mut lines).await;
    let proof = wire::register(&mut key, &create_js);
    send_line(&mut input, &proof).await;
    let js = read_line(&mut lines).await;
    let mut opts = js["opts"].clone();
    opts["allowCredentials"] = js["allow"].clone();
    let data = wire::authenticate(&mut key, &opts, &create_js["user"]["id"]);
    send_line(&mut input, &data).await;

    let (_dir, app, _, session) = native::setup().await;
    let query =
        format!("{CREATE}?authenticatorAttachment=cross-platform&name=My%20key&context=abc");
    let opts = get(&app, &session, &query).await;
    for field in [
        "attestation",
        "authenticatorSelection",
        "timeout",
        "excludeCredentials",
    ] {
        assert_eq!(opts[field], create_js[field], "{field}");
    }
    assert_eq!(opts["user"]["name"], create_js["user"]["name"]);
    let (proof, token, handle) = create(&app, &session, &mut key).await;
    let item = body(post(&app, &token, REGISTER, proof).await).await;
    for field in ["name", "deviceType", "backedUp", "transports", "aaguid"] {
        assert_eq!(js[field], item[field], "{field}");
    }
    assert_eq!(
        js["fields"],
        json!(item.as_object().unwrap().keys().collect::<Vec<_>>())
    );
    let opts = get(&app, "", GET).await;
    for field in ["rpId", "timeout", "userVerification", "allowCredentials"] {
        assert_eq!(opts[field], js["opts"][field], "{field}");
    }
    let (proof, cookie) = assertion(&app, &mut key, &item["credentialID"], &handle).await;
    let client = proof["response"]["response"]["clientDataJSON"]
        .as_str()
        .unwrap();
    let parsed: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(client).unwrap()).unwrap();
    let listed = get(&app, &session, "/passkey/list-user-passkeys").await;
    assert_eq!(listed[0], item);
    let check =
        json!({"item":listed[0],"response":proof["response"],"challenge":parsed["challenge"]});
    send_line(&mut input, &check).await;
    let result = body(post(&app, &cookie, AUTH, proof).await).await;
    let report = read_line(&mut lines).await;
    assert_eq!(
        report["result"],
        json!(result.as_object().unwrap().keys().collect::<Vec<_>>())
    );
    assert_eq!(report["verified"], true);
    drop(input);
    assert!(node.wait().await.unwrap().success());
}
