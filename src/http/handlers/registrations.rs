use crate::models::User;
use laravel::auth::{Auth, EmailVerification};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

pub async fn create() -> Page {
    inertia::render("Account", props! { mode => "register" })
}

#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[validate(required, max_length(100))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(254))]
    email: String,
    #[validate(required, min_length(12), password, confirmed)]
    password: Password,
}

pub async fn store(
    auth: Auth<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<Registration>,
) -> laravel::Result<Redirect> {
    let user = match create!(User {
        name: form.name,
        email: form.email,
        password: &form.password
    })
    .await
    {
        Ok(user) => user,
        Err(error) if laravel::db::is_unique_violation(&error) => {
            invalid!(email => "This email cannot be registered. Try signing in or resetting your password.");
        }
        Err(error) => return Err(error),
    };
    auth.login(&user).await?;
    verification.send_link(&user).await?;
    Ok(Redirect::to("/verify-email"))
}
