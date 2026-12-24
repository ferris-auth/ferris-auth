use super::*;

#[tokio::test]
async fn list_and_get() {
    let f = Fixture::init(true).await;
    let out = f.fetch(LIST, 200).await;
    assert_eq!(out["total"], 4);
    assert_eq!(out.as_object().unwrap().len(), 2);
    let row = &out["users"][0];
    let fields = "banExpires banReason banned createdAt displayUsername email emailVerified id image name phoneNumber phoneNumberVerified role twoFactorEnabled updatedAt username";
    assert_eq!(row.as_object().unwrap().len(), 16);
    for k in fields.split_whitespace() {
        assert!(row.get(k).is_some())
    }
    assert_eq!(row["name"], "alice");
    assert_eq!(row["createdAt"], "1970-01-01T00:00:00.001Z");
    let get = format!("{GET}?id={}", row["id"].as_str().unwrap());
    assert_eq!(&f.fetch(&get, 200).await, row);
    assert_eq!(
        f.fetch(&format!("{GET}?id={}", id()), 404).await["code"],
        "USER_NOT_FOUND"
    );
}
#[tokio::test]
async fn query_contract() {
    let f = Fixture::init(true).await;
    for (query, total, name) in [
        (
            "searchValue=AL&searchField=name&searchOperator=starts_with",
            1,
            "alice",
        ),
        (
            "searchValue=example.invalid&searchOperator=ends_with",
            4,
            "alice",
        ),
        ("searchValue=OB", 1, "bob"),
        ("filterField=role&filterValue=admin", 1, "manager"),
        (
            "searchValue=example&filterField=role&filterValue=user&sortBy=name&sortDirection=desc",
            2,
            "bob",
        ),
    ] {
        let out = f.fetch(&format!("{LIST}?{query}"), 200).await;
        assert_eq!(out["total"], total);
        assert_eq!(out["users"][0]["name"], name);
    }
    let args = "filterField=role&filterValue=user&sortBy=name&sortDirection=desc&limit=1&offset=1";
    let out = f.fetch(&format!("{LIST}?{args}"), 200).await;
    assert_eq!(out["total"], 2);
    assert_eq!(out["limit"], 1);
    assert_eq!(out["offset"], 1);
    assert_eq!(out["users"].as_array().unwrap().len(), 1);
    assert_eq!(out["users"][0]["name"], "alice");
    let first = f.fetch(&format!("{LIST}?limit=2&offset=0"), 200).await;
    assert!(first.get("offset").is_none());
    assert_eq!(first["users"].as_array().unwrap().len(), 2);
}
#[tokio::test]
async fn reject_unsupported() {
    let f = Fixture::init(true).await;
    for q in [
        "sortBy=password",
        "limit=101",
        "unknown=1",
        "filterField=secret&filterValue=x",
        "limit=1&limit=2",
        "sortBy=name%20desc",
        "searchOperator=nope&searchValue=a",
        "searchField=username&searchValue=bob",
        "offset=-1",
        "limit=1.5",
    ] {
        f.fetch(&format!("{LIST}?{q}"), 400).await;
    }
    f.fetch(GET, 400).await;
    f.fetch(&format!("{GET}?id=one&id=two"), 400).await;
    assert_eq!(
        f.fetch(&format!("{LIST}?searchValue=%25"), 200).await["total"],
        0
    );
}
