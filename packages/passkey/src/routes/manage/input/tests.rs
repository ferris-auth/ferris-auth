use super::*;

fn rejection(body: Value, update: bool) -> String {
    let Err((status, Json(value))) = parse(&body, update) else {
        panic!("invalid passkey request accepted");
    };
    assert_eq!(status, Code::BAD_REQUEST);
    assert_eq!(value["code"], "VALIDATION_ERROR");
    value["message"].as_str().unwrap().to_owned()
}

#[test]
fn reports_types_in_upstream_field_order_without_values() {
    for (body, kind) in [
        (Value::Null, "null"),
        (json!(false), "boolean"),
        (json!(1), "number"),
        (json!("sensitive"), "string"),
        (json!([{}]), "array"),
    ] {
        assert_eq!(
            rejection(body, true),
            format!("[body] Invalid input: expected object, received {kind}")
        );
    }
    assert_eq!(
        rejection(json!({"name":[]}), true),
        "[body.id] Invalid input: expected string, received undefined; \
         [body.name] Invalid input: expected string, received array; \
         [body.name] Too small: expected array to have >=1 items"
    );
    assert_eq!(
        rejection(json!({"id":{},"name":null}), true),
        "[body.id] Invalid input: expected string, received object; \
         [body.name] Invalid input: expected string, received null"
    );
}

#[test]
fn rename_trims_ecmascript_whitespace_and_delete_uses_only_id() {
    let body = json!({"id":"fixture","name":"\u{feff}\u{85}\u{feff}"});
    let edit = parse(&body, true).unwrap();
    assert_eq!(edit.id, "fixture");
    assert_eq!(edit.name, Some("\u{85}"));
    assert_eq!(
        rejection(json!({"id":"fixture","name":" \u{feff}\u{a0}"}), true),
        "[body.name] Too small: expected string to have >=1 characters"
    );
    let body = json!({"id":"fixture","name":false});
    let edit = parse(&body, false).unwrap();
    assert_eq!(edit.id, "fixture");
    assert_eq!(edit.name, None);
}
