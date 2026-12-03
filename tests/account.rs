use app::models::{Product, User};
use laravel::auth::{ResetPasswordEmail, VerificationEmail};
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn signup_requires_a_verified_email_before_opening_the_shop(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let response = app
        .post("/register")
        .json(json!({
            "name":"Coffee Counter", "email":"OWNER@example.test",
            "password":"sample-passphrase-345", "password_confirmation":"sample-passphrase-345"
        }))
        .await;
    response.assert_redirect_to("/verify-email").assert_authenticated();
    let owner = User::query()
        .filter(User::email.eq("owner@example.test"))
        .first()
        .await?
        .unwrap();
    app.get("/")
        .with_cookies_from(&response)
        .await
        .assert_redirect_to("/verify-email");
    let messages = mail.queued::<VerificationEmail>();
    assert_eq!(messages.len(), 1);
    app.get(&messages[0].mailable().url)
        .with_cookies_from(&response)
        .await
        .assert_redirect_to("/");
    app.get("/")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("shopName", &owner.name);
    let logout = app.post("/logout").with_cookies_from(&response).await;
    logout.assert_redirect_to("/login").assert_guest();
    app.get("/")
        .with_cookies_from(&response)
        .await
        .assert_redirect_to("/login");
    Ok(())
}

#[laravel::test]
async fn login_password_recovery_and_old_session_invalidation(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let owner = User::factory().create().await?;
    let login = app
        .post("/login")
        .json(json!({"email":owner.email,"password":"password"}))
        .await;
    login.assert_redirect_to("/").assert_authenticated_as(&owner);
    app.post("/forgot-password")
        .json(json!({"email":owner.email}))
        .await
        .assert_redirect();
    let messages = mail.queued::<ResetPasswordEmail>();
    let reset = json!({"token":messages[0].mailable().token, "email":owner.email, "password":"replacement-pass123", "password_confirmation":"replacement-pass123"});
    app.post("/reset-password")
        .json(reset.clone())
        .await
        .assert_redirect_to("/login");
    app.post("/reset-password").json(reset).await.assert_status(422);
    app.get("/")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/login");
    app.post("/login")
        .json(json!({"email":owner.email,"password":"password"}))
        .await
        .assert_status(422);
    app.post("/login")
        .json(json!({"email":owner.email,"password":"replacement-pass123"}))
        .await
        .assert_authenticated_as(&owner);
    Ok(())
}

#[laravel::test]
async fn login_attempts_are_limited(app: Application) {
    for _ in 0..8 {
        app.post("/login")
            .json(json!({"email":"missing@example.test","password":"incorrect"}))
            .await
            .assert_status(422);
    }
    app.post("/login")
        .json(json!({"email":"missing@example.test","password":"incorrect"}))
        .await
        .assert_status(429);
}

#[laravel::test]
async fn accounts_only_see_and_operate_their_own_shop(app: Application) -> laravel::Result<()> {
    let first = User::factory().create().await?;
    let second = User::factory().create().await?;
    let product = create!(Product {
        owner_id: first.id,
        name: "Coffee",
        category: "Drinks",
        unit: "item",
        stock: 10,
        low_stock: 2,
        price_basis: 1,
        price_centavos: 5000,
        active: true
    })
    .await?;
    let other = create!(Product {
        owner_id: second.id,
        name: "Snack",
        category: "Food",
        unit: "gram",
        stock: 100,
        low_stock: 2,
        price_basis: 100,
        price_centavos: 5000,
        active: true
    })
    .await?;
    let path = format!("/products/{}", product.id);
    let data = json!({"name":"Coffee","category":"Drinks","unit":"item","price_centavos":100,"price_basis":1,"low_stock":1,"active":false});
    app.put(&path).acting_as(&second).json(data).await.assert_not_found();
    app.delete(&path).acting_as(&second).await.assert_not_found();
    app.post(format!("{path}/stock"))
        .acting_as(&second)
        .json(json!({"quantity":1,"reason":"Delivery"}))
        .await
        .assert_not_found();
    let checkout =
        |id: i64| json!({"items":[{"product_id":id,"quantity":1}],"cash_centavos":5000,"checkout_key":"same-key"});
    app.post("/sales")
        .acting_as(&second)
        .json(checkout(product.id))
        .await
        .assert_not_found();
    app.assert_database_has(
        "products",
        json!({"id":product.id,"active":true,"stock":10,"price_centavos":5000}),
    )
    .await;
    app.post("/sales")
        .acting_as(&first)
        .json(checkout(product.id))
        .await
        .assert_redirect();
    app.get("/")
        .acting_as(&second)
        .await
        .assert_inertia()
        .has_count("products", 1)
        .equals("products.0.name", "Snack")
        .has_count("sales", 0);
    app.post("/sales")
        .acting_as(&second)
        .json(checkout(other.id))
        .await
        .assert_redirect();
    app.assert_database_count("sales", 2).await;
    Ok(())
}

#[laravel::test]
async fn guests_and_unverified_accounts_cannot_change_stock(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;
    app.post("/products").json(json!({})).await.assert_status(401);
    app.post("/sales").json(json!({})).await.assert_status(401);
    app.post("/products")
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_status(403);
    Ok(())
}

#[laravel::test]
async fn legacy_data_stays_private_until_the_operator_assigns_it(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let legacy = create!(Product {
        name: "Legacy coffee",
        category: "Coffee",
        unit: "item",
        stock: 7,
        low_stock: 1,
        price_basis: 1,
        price_centavos: 7500,
        active: true
    })
    .await?;
    app.get("/")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("products", 0);
    app.command_args(["shop:assign-legacy", owner.email.as_str()])
        .await
        .assert_successful()
        .assert_output_contains("Preview only: 1 products");
    app.get("/")
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("products", 0);
    app.command_args(["shop:assign-legacy", owner.email.as_str(), "--apply"])
        .await
        .assert_successful();
    app.assert_database_has("products", json!({"id":legacy.id,"owner_id":owner.id,"stock":7}))
        .await;
    Ok(())
}
