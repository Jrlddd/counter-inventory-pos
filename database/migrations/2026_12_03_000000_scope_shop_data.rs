use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // Pre-account records have no verified owner and stay private until an operator assigns them.
    tx.schema().alter("products", |t| {
        t.foreign_id("owner_id").nullable().references("users");
        t.index(["owner_id", "name"]);
    }).await?;
    tx.schema().alter("sales", |t| {
        t.foreign_id("owner_id").nullable().references("users");
        t.drop_unique(["checkout_key"]);
        t.unique(["owner_id", "checkout_key"]);
        t.index(["owner_id", "id"]);
    }).await?;

    let demo = db::query!(tx, "SELECT password FROM users WHERE email = 'test@example.com'").select_one().await?;
    if let Some(row) = demo {
        let hash = row.try_get::<laravel::hash::PasswordHash>("password")?;
        if laravel::hash::check("password", &hash).await {
            db::query!(tx, "UPDATE users SET password = 'disabled-demo', remember_token = NULL, email_verified_at = NULL WHERE email = 'test@example.com'").update().await?;
        }
    }
    Ok(())
}
