use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_see_the_login_page(app: Application) {
    app.get("/").await.assert_redirect_to("/login");
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Account")
        .equals("mode", "login");
}
