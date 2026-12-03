use crate::http::handlers::products;
use crate::models::User;
use laravel::auth::{Authenticated, EmailVerification, InvalidVerificationLink, MustVerifyEmail};
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::url::InvalidSignature;

#[laravel::auth::page(verification_notice)]
pub async fn show(user: Authenticated<User>) -> Response {
    if user.has_verified_email() {
        return Redirect::to("/").into_response();
    }
    let config = laravel::config();
    let local_log_mail = config.app.env.is_local() && config.mail.default == "log";
    inertia::render(
        "Account",
        props! { mode => "verify", email => &user.email, localLogMail => local_log_mail },
    )
    .into_response()
}

pub async fn store(user: Authenticated<User>, verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    if user.has_verified_email() {
        return Ok(Redirect::to("/"));
    }
    verification.send_link(&user).await?;
    Ok(Redirect::to("/verify-email").with("status", "A new verification link is on its way."))
}

#[laravel::auth::page(verify_email)]
pub async fn update(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    if let Err(error) = verification.verify().await {
        if error.is::<InvalidSignature>() || error.is::<InvalidVerificationLink>() {
            return Ok(
                Redirect::to("/verify-email").with("status", "That link is invalid or expired. Request a new link.")
            );
        }
        return Err(error);
    }
    Ok(Redirect::intended(products::index, ()))
}
