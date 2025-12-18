use migration::Migrator;
use sea_orm_migration::cli;

#[tokio::main]
async fn main() -> Result<(), sea_orm_migration::DbErr> {
    cli::run_cli(Migrator).await;
    Ok(())
}