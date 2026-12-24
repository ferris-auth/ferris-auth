use crate::adapters::{Adapter, Operation::System};
use crate::storage::Connection;
use auth_core::storage::system::Op;
use libsql::Result;
use uuid::Uuid;

pub(super) async fn bootstrap(
    adapter: Adapter,
    db: &Connection,
    user: &str,
    now: i64,
) -> Result<()> {
    let org = Uuid::now_v7().to_string();
    let member = Uuid::now_v7().to_string();
    for op in [
        Op::Organization(&org, now),
        Op::Owner {
            id: &member,
            user,
            org: &org,
            now,
        },
        Op::Home(&org),
    ] {
        if adapter.execute(db, System(op)).await? != 1 {
            return Err(libsql::Error::Misuse("Bootstrap state changed".into()));
        }
    }
    Ok(())
}
