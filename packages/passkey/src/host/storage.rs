use super::AuthResult;
use auth_core::storage::passkeys::Op;
use std::ops::Deref;

/// Decoded in place while the host cursor still points at the record.
pub trait Row {
    fn text(&self, column: i32) -> AuthResult<Option<String>>;
    fn number(&self, column: i32) -> AuthResult<Option<i64>>;
}

/// Use a write transaction for metadata edits and a consistent read for listing.
/// Take consumes a live challenge exactly once. Add and Advance must enforce
/// the owner/session and counter predicates atomically in the host store.
pub trait Storage: Send + Sync + 'static {
    type Db: Send + Sync;
    type Tx: Deref<Target = Self::Db> + Send + Sync;
    fn connect(&self) -> AuthResult<Self::Db>;
    fn begin(
        &self,
        db: &Self::Db,
        write: bool,
    ) -> impl Future<Output = AuthResult<Self::Tx>> + Send;
    fn end(&self, tx: Self::Tx, commit: bool) -> impl Future<Output = AuthResult<()>> + Send;
    fn read<T: Send>(
        &self,
        db: &Self::Db,
        op: Op<'_>,
        decode: fn(&dyn Row) -> AuthResult<T>,
    ) -> impl Future<Output = AuthResult<Vec<T>>> + Send;
    fn write(&self, db: &Self::Db, op: Op<'_>) -> impl Future<Output = AuthResult<u64>> + Send;
}
