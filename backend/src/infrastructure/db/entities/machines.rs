use sea_orm::entity::prelude::*;

/// `machines` テーブルの SeaORM エンティティ
#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "machines")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub name: String,
    pub mac_address: String,
    pub broadcast_address: String,
    pub wol_port: i16,
    pub description: Option<String>,
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_one = "super::check_hosts::Entity")]
    CheckHost,
    #[sea_orm(has_many = "super::wake_histories::Entity")]
    WakeHistories,
}

impl Related<super::check_hosts::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::CheckHost.def()
    }
}

impl Related<super::wake_histories::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::WakeHistories.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
