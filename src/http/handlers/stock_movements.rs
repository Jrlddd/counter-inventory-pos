use crate::models::User;
use laravel::db;
use laravel::prelude::*;
use laravel::validation::invalid;

#[laravel::input]
#[validate(authenticated)]
pub struct StockInput {
    #[validate(min_value(-100000000), max_value(100000000))]
    pub quantity: i64,
    #[validate(required, max_length(255))]
    pub reason: String,
}

pub async fn store(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<StockInput>,
) -> laravel::Result<Redirect> {
    if input.quantity == 0 {
        invalid!(quantity => "Enter a positive or negative stock adjustment.");
    }
    db::transaction(async |tx| {
        db::query!(tx, "SELECT id FROM products WHERE id = {id} AND owner_id = {user.id} FOR UPDATE").select_one().await?.or_abort(404)?;
        let changed = db::query!(tx, "UPDATE products SET stock = stock + {input.quantity}, updated_at = CURRENT_TIMESTAMP WHERE id = {id} AND owner_id = {user.id} AND stock + {input.quantity} BETWEEN 0 AND 100000000").update().await?;
        if changed == 0 {
            invalid!(quantity => "Product missing, or adjustment would put stock outside the allowed range.");
        }
        db::query!(tx, "INSERT INTO stock_movements (product_id, quantity, reason, created_at, updated_at) VALUES ({id}, {input.quantity}, {input.reason}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)").insert().await?;
        Ok(())
    }).await?;
    Ok(Redirect::to("/"))
}
