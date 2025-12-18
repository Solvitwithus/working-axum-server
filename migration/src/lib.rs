pub use sea_orm_migration::prelude::*;


mod m20251218_061234_create_table_notes;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
       
            Box::new(m20251218_061234_create_table_notes::Migration),
        ]
    }
}
