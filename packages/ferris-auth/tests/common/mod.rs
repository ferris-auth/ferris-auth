#![allow(dead_code, unused_imports)]
mod dispatch;
use ferris_auth::plugins::organization::{ApiError, Organization};
use dispatch::selected;
pub use dispatch::verify_key;
pub use libsql::{Connection, params};
pub use serde_json::json;
pub fn id() -> String {
    uuid::Uuid::now_v7().to_string()
}
pub struct Fixture {
    pub db: Connection,
    pub org: String,
    pub owner: String,
    pub admin: String,
    pub member: String,
    pub user: String,
    pub mid: String,
}
pub async fn setup() -> Fixture {
    let db = libsql::Builder::new_local(":memory:")
        .build()
        .await
        .unwrap()
        .connect()
        .unwrap();
    if let Ok(root) = std::env::var("AUTH_RUST_SRC") {
        for f in [
            "auth.sql",
            "auth/schema/session.sql",
            "auth/identity/factors.sql",
            "auth/identity/models.sql",
            "auth/schema/passkey.sql",
            "auth/identity/teams.sql",
            "auth/schema/state.sql",
            "auth/schema/workspace.sql",
            "auth/schema/guards.sql",
            "auth/schema/identity.sql",
        ] {
            let sql = std::fs::read_to_string(std::path::Path::new(&root).join(f)).unwrap();
            db.execute_batch(&sql).await.unwrap();
        }
    } else {
        db.execute_batch(include_str!("../schema.sql"))
            .await
            .unwrap();
    }
    let (o, a, user) = (id(), id(), id());
    for u in [&o, &a, &user] {
        db.execute(
            "INSERT INTO user(id,name,email,createdAt,updatedAt)
         VALUES(?,'Test',?,1,1)",
            params![u.as_str(), format!("{u}@example.invalid")],
        )
        .await
        .unwrap();
    }
    let org = provision(&db, &o, "Example", "example").await.unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let mid = id();
    for (u, m, r) in [(&a, id(), "admin"), (&user, mid.clone(), "member")] {
        db.execute(
            "INSERT INTO member(id,userId,organizationId,role,createdAt)
            VALUES(?,?,?,?,1)",
            params![m, u.as_str(), org.as_str(), r],
        )
        .await
        .unwrap();
    }
    let (owner, admin, member) = (id(), id(), id());
    for (s, u) in [(&owner, &o), (&admin, &a), (&member, &user)] {
        db.execute("INSERT INTO session(id,userId,activeOrganizationId,token,createdAt,updatedAt,expiresAt)
            VALUES(?,?,?,?,1,1,9999999999999)",params![s.as_str(),u.as_str(),org.as_str(),id()]).await.unwrap();
    }
    Fixture {
        db,
        org,
        owner,
        admin,
        member,
        user,
        mid,
    }
}
use serde_json::Value;
pub async fn call(
    db: &Connection,
    session: &str,
    path: &str,
    body: Value,
) -> Result<Value, ApiError> {
    if path.starts_with("/api-key/") {
        return auth_api_key::call_with(selected().key_compiler(), db, session, path, body)
            .await
            .map_err(|e| ApiError {
                code: e.code,
                status: e.status,
            });
    }
    Organization { teams: true }
        .call_with(selected(), db, session, path, body)
        .await
}
pub async fn provision(
    db: &Connection,
    owner: &str,
    name: &str,
    slug: &str,
) -> Result<Value, ApiError> {
    Organization { teams: true }
        .provision_with(selected(), db, owner, name, slug)
        .await
}
