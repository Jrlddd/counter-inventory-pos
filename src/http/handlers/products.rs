use crate::models::{Product, User};
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

#[laravel::input]
#[validate(authenticated)]
pub struct ProductInput {
    #[validate(required, max_length(120))]
    pub name: String,
    #[validate(required, max_length(60))]
    pub category: String,
    #[validate(one_of("item", "gram"))]
    pub unit: String,
    #[validate(min_value(1), max_value(100000000))]
    pub price_centavos: i64,
    #[validate(min_value(1), max_value(1000))]
    pub price_basis: i64,
    #[validate(min_value(0), max_value(100000000))]
    pub low_stock: i64,
    pub active: bool,
}

#[laravel::auth::page(home)]
pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let products = Product::query()
        .filter(Product::owner_id.eq(user.id))
        .order_by(Product::name.asc())
        .get()
        .await?;
    let sales = db::query!("SELECT id, checkout_key, total_centavos, cash_centavos, items, created_at::text AS sold_at FROM sales WHERE owner_id = {user.id} ORDER BY id DESC LIMIT 100").select_as::<Sale>().await?;
    let daily_sales = db::query!("SELECT COALESCE(SUM(total_centavos), 0)::bigint FROM sales
        WHERE owner_id = {user.id} AND created_at >= (date_trunc('day', CURRENT_TIMESTAMP AT TIME ZONE 'Asia/Manila') AT TIME ZONE 'Asia/Manila') AT TIME ZONE 'UTC'").scalar::<i64>().await?.unwrap_or(0);
    Ok(inertia::render(
        "Shop",
        props! { products, sales, shopName => &user.name, dailySales => daily_sales },
    ))
}

#[derive(serde::Serialize, db::FromRow)]
struct Sale {
    id: i64,
    checkout_key: String,
    total_centavos: i64,
    cash_centavos: i64,
    items: serde_json::Value,
    sold_at: String,
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<ProductInput>) -> laravel::Result<Redirect> {
    check_basis(&input)?;
    create!(Product {
        owner_id: user.id,
        name: input.name,
        category: input.category,
        unit: input.unit,
        price_centavos: input.price_centavos,
        price_basis: input.price_basis,
        stock: 0,
        low_stock: input.low_stock,
        active: input.active,
    })
    .await?;
    Ok(Redirect::to("/"))
}

pub async fn update(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<ProductInput>,
) -> laravel::Result<Redirect> {
    check_basis(&input)?;
    db::transaction(async |tx| {
        db::query!(
            tx,
            "SELECT id FROM products WHERE id = {id} AND owner_id = {user.id} FOR UPDATE"
        )
        .select_one()
        .await?
        .or_abort(404)?;
        let mut product = Product::find_or_fail(id).await?;
        if product.unit != input.unit && product.stock != 0 {
            invalid!(unit => "Set stock to zero before changing the selling unit.");
        }
        update!(product {
            name: &input.name,
            category: &input.category,
            unit: &input.unit,
            price_centavos: input.price_centavos,
            price_basis: input.price_basis,
            low_stock: input.low_stock,
            active: input.active,
        })
        .await?;
        Ok(())
    })
    .await?;
    Ok(Redirect::to("/"))
}

pub async fn destroy(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    db::query!("UPDATE products SET active = false, updated_at = CURRENT_TIMESTAMP WHERE id = {id} AND owner_id = {user.id} RETURNING id").update_returning().await?.or_abort(404)?;
    Ok(Redirect::to("/"))
}

fn check_basis(input: &ProductInput) -> laravel::Result<()> {
    if input.unit == "item" && input.price_basis != 1 {
        invalid!(price_basis => "Per-item products must use a price basis of 1.");
    }
    Ok(())
}
