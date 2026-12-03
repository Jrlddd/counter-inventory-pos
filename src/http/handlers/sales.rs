use crate::models::{Product, User};
use laravel::db;
use laravel::prelude::*;
use laravel::validation::invalid;
use std::collections::BTreeMap;

#[laravel::input]
#[validate(authenticated)]
pub struct Checkout {
    #[validate(required, max_length(80))]
    pub checkout_key: String,
    #[validate(min_value(0), max_value(100000000000))]
    pub cash_centavos: i64,
    pub expected_total: Option<i64>,
    #[validate(required, min_items(1), max_items(100))]
    pub items: Vec<CheckoutItem>,
}

#[laravel::input]
pub struct CheckoutItem {
    pub product_id: i64,
    #[validate(min_value(1), max_value(100000000))]
    pub quantity: i64,
}

pub fn line_total(price: i64, quantity: i64, basis: i64) -> i64 {
    (price * quantity + basis / 2) / basis
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<Checkout>) -> laravel::Result<Redirect> {
    db::transaction(async |tx| {
        db::query!(tx, "SELECT pg_advisory_xact_lock(hashtextextended({input.checkout_key}, {user.id}))").select_one().await?;
        let mut quantities = BTreeMap::<i64, i64>::new();
        for item in &input.items {
            *quantities.entry(item.product_id).or_default() += item.quantity;
        }
        if let Some(prior) = db::query!(tx, "SELECT cash_centavos, items FROM sales WHERE owner_id = {user.id} AND checkout_key = {input.checkout_key}").select_one().await? {
            let items = prior.try_get::<serde_json::Value>("items")?;
            let same_items = items.as_array().is_some_and(|lines| lines.len() == quantities.len() && lines.iter().all(|line| {
                line["product_id"].as_i64().and_then(|id| quantities.get(&id).copied())
                    .is_some_and(|quantity| Some(quantity) == line["quantity"].as_i64())
            }));
            if !same_items || input.cash_centavos != prior.try_get::<i64>("cash_centavos")? {
                invalid!(checkout_key => "This checkout was already completed with different details. Check sales history before starting a new order.");
            }
            return Ok(());
        }
        let mut total = 0_i64;
        let mut snapshot = Vec::new();
        for (id, quantity) in quantities {
            db::query!(tx, "SELECT id FROM products WHERE id = {id} AND owner_id = {user.id} FOR UPDATE").select_one().await?.or_abort(404)?;
            let product = Product::find_or_fail(id).await?;
            if !product.active || product.stock < quantity {
                invalid!(items => format!("{} is unavailable or has insufficient stock.", product.name));
            }
            let amount = line_total(product.price_centavos, quantity, product.price_basis);
            total += amount;
            snapshot.push(serde_json::json!({"product_id": id, "name": product.name, "unit": product.unit, "quantity": quantity, "price_centavos": product.price_centavos, "price_basis": product.price_basis, "total_centavos": amount}));
            db::query!(tx, "UPDATE products SET stock = stock - {quantity}, updated_at = CURRENT_TIMESTAMP WHERE id = {id} AND owner_id = {user.id}").update().await?;
            let reason = "Sale";
            let delta = -quantity;
            db::query!(tx, "INSERT INTO stock_movements (product_id, quantity, reason, created_at, updated_at) VALUES ({id}, {delta}, {reason}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)").insert().await?;
        }
        if input.expected_total.is_some_and(|expected| expected != total) {
            invalid!(items => "The price changed. Review the updated order total and collect the correct payment.");
        }
        if total <= 0 || input.cash_centavos < total {
            invalid!(cash_centavos => "Cash received must cover the total, and the total must be positive.");
        }
        let items = serde_json::Value::Array(snapshot);
        db::query!(tx, "INSERT INTO sales (owner_id, checkout_key, total_centavos, cash_centavos, items, created_at, updated_at) VALUES ({user.id}, {input.checkout_key}, {total}, {input.cash_centavos}, {items}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)").insert().await?;
        Ok(())
    }).await?;
    Ok(Redirect::to("/"))
}

#[cfg(test)]
mod tests {
    use super::line_total;
    #[test]
    fn prices_by_weight_round_once_to_centavos() {
        assert_eq!(line_total(12000, 75, 100), 9000);
        assert_eq!(line_total(999, 5, 100), 50);
        assert_eq!(line_total(8500, 2, 1), 17000);
    }
}
