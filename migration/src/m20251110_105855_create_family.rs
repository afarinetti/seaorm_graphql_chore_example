use sea_orm_migration::{prelude::*, schema::*};

use crate::sea_orm::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Family::Table)
                    .if_not_exists()
                    .col(uuid(Family::Id).primary_key())
                    .col(string(Family::Name))
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Family::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
pub enum Family {
    Table,
    Id,
    Name,
}
