use app::models::{Product, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn chicharon(owner: &User) -> laravel::Result<Product> {
    create!(Product {
        owner_id: owner.id,
        name: "Chicharon",
        category: "Snacks",
        unit: "gram",
        price_centavos: 12000,
        price_basis: 100,
        stock: 1000,
        low_stock: 100,
        active: true,
    })
    .await
}

#[laravel::test]
async fn weighted_checkout_deducts_stock_and_is_idempotent(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let product = chicharon(&owner).await?;
    let order = json!({"checkout_key": "test-weighted", "cash_centavos": 10000, "items": [{"product_id": product.id, "quantity": 75}]});
    app.post("/sales")
        .acting_as(&owner)
        .json(order.clone())
        .await
        .assert_redirect();
    app.post("/sales").acting_as(&owner).json(order).await.assert_redirect();
    app.assert_database_has("products", json!({"id": product.id, "stock": 925}))
        .await;
    app.assert_database_has(
        "sales",
        json!({"checkout_key": "test-weighted", "total_centavos": 9000, "cash_centavos": 10000}),
    )
    .await;
    app.assert_database_count("sales", 1).await;
    app.assert_database_count("stock_movements", 1).await;
    Ok(())
}

#[laravel::test]
async fn insufficient_cash_rolls_back_stock_and_sale(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let product = chicharon(&owner).await?;
    app.post("/sales").acting_as(&owner).json(json!({"checkout_key": "short-cash", "cash_centavos": 1, "items": [{"product_id": product.id, "quantity": 75}]})).await.assert_status(422);
    app.assert_database_has("products", json!({"id": product.id, "stock": 1000}))
        .await;
    app.assert_database_count("sales", 0).await;
    app.assert_database_count("stock_movements", 0).await;
    Ok(())
}

#[laravel::test]
async fn duplicate_cart_lines_cannot_oversell(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let product = chicharon(&owner).await?;
    app.post("/sales").acting_as(&owner).json(json!({"checkout_key": "oversell", "cash_centavos": 999999, "items": [{"product_id": product.id, "quantity": 600}, {"product_id": product.id, "quantity": 600}]})).await.assert_status(422);
    app.assert_database_has("products", json!({"id": product.id, "stock": 1000}))
        .await;
    app.assert_database_count("sales", 0).await;
    Ok(())
}

#[laravel::test]
async fn products_can_be_created_edited_and_archived(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let data = json!({"name": "Latte", "category": "Coffee", "unit": "item", "price_centavos": 8500, "price_basis": 1, "low_stock": 5, "active": true});
    app.post("/products")
        .acting_as(&owner)
        .json(data.clone())
        .await
        .assert_redirect();
    let product = Product::query().first().await?.unwrap();
    app.assert_database_has("products", json!({"id": product.id, "stock": 0}))
        .await;
    let mut edited = data;
    edited["price_centavos"] = json!(9000);
    app.put(format!("/products/{}", product.id))
        .acting_as(&owner)
        .json(edited)
        .await
        .assert_redirect();
    app.assert_database_has("products", json!({"id": product.id, "price_centavos": 9000}))
        .await;
    app.delete(format!("/products/{}", product.id))
        .acting_as(&owner)
        .await
        .assert_redirect();
    app.assert_database_has("products", json!({"id": product.id, "active": false}))
        .await;
    Ok(())
}

#[laravel::test]
async fn stock_adjustments_reject_negative_balance(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let product = chicharon(&owner).await?;
    let path = format!("/products/{}/stock", product.id);
    app.post(&path)
        .acting_as(&owner)
        .json(json!({"quantity": 500, "reason": "Delivery"}))
        .await
        .assert_redirect();
    app.post(&path)
        .acting_as(&owner)
        .json(json!({"quantity": -2000, "reason": "Spoilage"}))
        .await
        .assert_status(422);
    app.assert_database_has("products", json!({"id": product.id, "stock": 1500}))
        .await;
    app.assert_database_count("stock_movements", 1).await;
    Ok(())
}

#[laravel::test]
async fn invalid_products_and_empty_carts_are_rejected(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    app.post("/products").acting_as(&owner).json(json!({"name": "Invalid", "category": "Coffee", "unit": "item", "price_centavos": 0, "price_basis": 100, "low_stock": 5, "active": true})).await.assert_status(422);
    app.post("/sales")
        .acting_as(&owner)
        .json(json!({"checkout_key": "empty", "cash_centavos": 0, "items": []}))
        .await
        .assert_status(422);
    app.assert_database_count("sales", 0).await;
    app.assert_database_count("products", 0).await;
    Ok(())
}

#[laravel::test]
async fn changed_price_and_conflicting_checkout_retry_do_not_deduct_stock(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let product = chicharon(&owner).await?;
    let mut order = json!({"checkout_key":"retry-test","expected_total":8000,"cash_centavos":10000,"items":[{"product_id":product.id,"quantity":75}]});
    app.post("/sales")
        .acting_as(&owner)
        .json(order.clone())
        .await
        .assert_status(422);
    order["expected_total"] = json!(9000);
    app.post("/sales")
        .acting_as(&owner)
        .json(order.clone())
        .await
        .assert_redirect();
    order["cash_centavos"] = json!(11000);
    app.post("/sales")
        .acting_as(&owner)
        .json(order)
        .await
        .assert_status(422);
    app.assert_database_has("products", json!({"id":product.id,"stock":925}))
        .await;
    app.get("/")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .equals("dailySales", 9000);
    Ok(())
}
