pub use sea_orm_migration::prelude::*;

mod m20251110_105855_create_family;
mod m20251110_110938_create_family_member;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20251110_105855_create_family::Migration),
            Box::new(m20251110_110938_create_family_member::Migration),
        ]
    }
}
