use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "eligible_session")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: String,
    #[sea_orm(column_name = "userId")]
    pub user_id: String,
    pub token: String,
    #[sea_orm(column_name = "expiresAt")]
    pub expires_at: i64,
    #[sea_orm(column_name = "userAgent")]
    pub user_agent: Option<String>,
    #[sea_orm(column_name = "createdAt")]
    pub created_at: i64,
    #[sea_orm(column_name = "updatedAt")]
    pub updated_at: i64,
    #[sea_orm(column_name = "activeOrganizationId")]
    pub active_organization_id: String,
    pub home: bool,
    #[sea_orm(column_name = "allowedFrom")]
    pub allowed_from: Option<i64>,
    #[sea_orm(column_name = "ipAddress")]
    pub ip_address: Option<String>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}
impl ActiveModelBehavior for ActiveModel {}
