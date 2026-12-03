use crate::models::User;
use laravel::console::{Console, command};
use laravel::db;
use laravel::prelude::*;

/// Preview the pre-account inventory and receipts, or assign them to their verified owner.
#[command("shop:assign-legacy")]
async fn assign(
    /// The verified shop owner's email address.
    email: String,
    /// Assign all unowned records to this account.
    #[arg(long)]
    apply: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let email = email.trim().to_lowercase();
    let owner = User::query()
        .filter(User::email.eq(&email) & User::email_verified_at.is_not_null())
        .first()
        .await?
        .or_abort(404)?;
    let (products, sales) = db::transaction(async |tx| {
        if apply {
            db::query!(tx, "SELECT pg_advisory_xact_lock(314159, 271828)")
                .select_one()
                .await?;
            let products = db::query!(tx, "UPDATE products SET owner_id = {owner.id} WHERE owner_id IS NULL")
                .update()
                .await?;
            let sales = db::query!(tx, "UPDATE sales SET owner_id = {owner.id} WHERE owner_id IS NULL")
                .update()
                .await?;
            Ok((products as i64, sales as i64))
        } else {
            let products = db::query!(tx, "SELECT count(*) FROM products WHERE owner_id IS NULL")
                .scalar::<i64>()
                .await?
                .unwrap_or(0);
            let sales = db::query!(tx, "SELECT count(*) FROM sales WHERE owner_id IS NULL")
                .scalar::<i64>()
                .await?
                .unwrap_or(0);
            Ok((products, sales))
        }
    })
    .await?;
    let decision = if apply { "Assigned" } else { "Preview only" };
    console.line(format!(
        "{decision}: {products} products and {sales} sales for {email}."
    ));
    Ok(())
}
