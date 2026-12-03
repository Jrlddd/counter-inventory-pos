use crate::http::handlers::{passwords, products, registrations, sales, sessions, stock_movements, verification};
use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route
            .post("/login", sessions::store)
            .middleware(Throttle::per_minute(8).bucket("login"));
        route.get("/register", registrations::create);
        route
            .post("/register", registrations::store)
            .middleware(Throttle::per_hour(8).bucket("register"));
        route.get("/forgot-password", passwords::create);
        route
            .post("/forgot-password", passwords::store)
            .middleware(Throttle::per_minute(4).bucket("forgot"));
        route.get("/reset-password/{token}", passwords::edit);
        route
            .post("/reset-password", passwords::update)
            .middleware(Throttle::per_minute(6).bucket("reset"));
    });
    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);
        route.get("/verify-email", verification::show);
        route
            .post("/verify-email", verification::store)
            .middleware(Throttle::per_minute(2).bucket("resend"));
        route
            .get("/verify-email/{id}/{hash}", verification::update)
            .middleware(Throttle::per_minute(8).bucket("verify"));
        route.middleware(RequireVerifiedEmail).group(|route| {
            route.get("/", products::index);
            route.post("/products", products::store);
            route.put("/products/{id}", products::update);
            route.delete("/products/{id}", products::destroy);
            route.post("/products/{id}/stock", stock_movements::store);
            route.post("/sales", sales::store);
        });
    });
    route.fallback(async || laravel::abort(404));
}
