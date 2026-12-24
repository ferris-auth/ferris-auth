#![cfg(feature = "sea-orm")]
use ferris_auth::adapters::sea_orm_adapter::{
    SeaOrmAdapter,
    sea_query::{Expr, Query},
};

#[tokio::test]
async fn roundtrip_bytes_and_typed_null_on_the_original_transaction() {
    let db = libsql::Builder::new_local(":memory:")
        .build()
        .await
        .unwrap();
    let c = db.connect().unwrap();
    c.execute("CREATE TABLE sample(data BLOB)", ())
        .await
        .unwrap();
    let tx = c.transaction().await.unwrap();
    let mut insert = Query::insert();
    insert.into_table("sample").columns(["data"]);
    let expected = [Some(vec![0u8, 255, 9]), Some(vec![]), None];
    for value in &expected {
        insert.values_panic([Expr::val(value.clone())]);
    }
    assert_eq!(SeaOrmAdapter.write(&tx, &insert).await.unwrap(), 3);
    let plan = Query::select().column("data").from("sample").to_owned();
    let mut rows = SeaOrmAdapter.read(&tx, &plan).await.unwrap();
    for value in expected {
        let row = rows.next().await.unwrap().unwrap();
        assert!(row.get::<Option<Vec<u8>>>(0).unwrap() == value);
    }
    drop(rows);
    tx.rollback().await.unwrap();
    let mut rows = SeaOrmAdapter.read(&c, &plan).await.unwrap();
    assert!(rows.next().await.unwrap().is_none());
}
