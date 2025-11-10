use sea_orm_migration::{prelude::*, schema::*};

use crate::m20251110_105855_create_family::Family;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(FamilyMember::Table)
                    .if_not_exists()
                    .col(uuid(FamilyMember::Id).primary_key())
                    .col(string(FamilyMember::FirstName))
                    .col(string(FamilyMember::LastName))
                    .to_owned(),
            )
            .await?;

        manager
            .create_foreign_key(
                ForeignKey::create()
                    .name("FK_family_family_member")
                    .from(FamilyMember::Table, FamilyMember::Id)
                    .to(Family::Table, Family::Id)
                    .on_delete(ForeignKeyAction::Cascade)
                    .on_update(ForeignKeyAction::Cascade)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_foreign_key(
                ForeignKey::drop()
                    .name("FK_family_family_member")
                    .to_owned(),
            )
            .await?;

        manager
            .drop_table(Table::drop().table(FamilyMember::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
pub enum FamilyMember {
    Table,
    Id,
    FirstName,
    LastName,
}
