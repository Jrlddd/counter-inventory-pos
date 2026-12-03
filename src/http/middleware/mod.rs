mod handle_inertia_requests;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

#[middleware]
pub async fn private_pages(request: Request, next: Next) -> Response {
    next.run(request)
        .await
        .with_header("cache-control", "private, no-store")
        .with_header("referrer-policy", "same-origin")
        .with_header("x-content-type-options", "nosniff")
        .with_header("x-frame-options", "DENY")
}
