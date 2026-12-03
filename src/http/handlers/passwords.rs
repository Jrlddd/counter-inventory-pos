use crate::models::User;
use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

pub async fn create() -> Page {
    inertia::render("Account", props! { mode => "forgot" })
}

#[laravel::input]
#[validate(anyone)]
pub struct Forgot {
    #[transform(lowercase)]
    #[validate(required, email, max_length(254))]
    email: String,
}
pub async fn store(passwords: Passwords<User>, Valid(form): Valid<Forgot>) -> laravel::Result<Redirect> {
    passwords.send_reset_link(&form.email).await?;
    Ok(Redirect::to("/forgot-password").with(
        "status",
        "If that email has an account, we’ve sent a password reset link.",
    ))
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

#[laravel::auth::page(reset_password)]
pub async fn edit(Params(token): Params<String>, Query(link): Query<ResetLink>) -> Page {
    inertia::render("Account", props! { mode => "reset", email => link.email, token })
}

#[laravel::input]
#[validate(anyone)]
pub struct Reset {
    #[validate(required, max_length(255))]
    token: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(254))]
    email: String,
    #[validate(required, min_length(12), password, confirmed)]
    password: Password,
}
pub async fn update(passwords: Passwords<User>, Valid(form): Valid<Reset>) -> laravel::Result<Redirect> {
    passwords.reset(&form.email, &form.token, &form.password).await?;
    Ok(Redirect::to("/login").with("status", "Password updated. Sign in with your new password."))
}
