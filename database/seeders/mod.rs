use laravel::db::seeder;

#[seeder(default)]
pub async fn database() -> laravel::Result<()> {
    Ok(())
}
