//! Explicit opt-in. The Cargo feature alone does not switch any application.
pub use auth_sea_orm::{SeaOrmAdapter, sea_query};

impl From<SeaOrmAdapter> for super::Adapter {
    fn from(a: SeaOrmAdapter) -> Self {
        Self::SeaOrm(a)
    }
}
