use laravel::config::{app::Environment, session::Driver};
use laravel::console::{Console, command};

/// Check production account settings before accepting shop registrations.
#[command("shop:check-launch")]
async fn check(console: &mut Console) -> u8 {
    let config = laravel::config();
    let https = config.app.url.starts_with("https://");
    let checks = [
        (
            matches!(config.app.env, Environment::Production),
            "Set APP_ENV=production.",
        ),
        (!config.app.debug, "Set APP_DEBUG=false."),
        (https, "Set APP_URL to the public HTTPS address."),
        (
            config.app.key.as_ref().is_some_and(|k| !k.is_empty()),
            "Provide the production APP_KEY.",
        ),
        (
            config.session.secure.unwrap_or(https) && config.session.http_only,
            "Enable secure and HTTP-only session cookies.",
        ),
        (
            matches!(config.session.driver, Driver::Database | Driver::Redis),
            "Use database or Redis sessions.",
        ),
        (
            matches!(config.cache.default.as_str(), "database" | "redis"),
            "Use a shared database or Redis cache for recovery tokens and throttling.",
        ),
        (
            config.mail.default != "log",
            "Configure a delivery provider for verification and recovery emails.",
        ),
        (
            matches!(config.queue.default.as_str(), "database" | "redis" | "sqs"),
            "Use a persistent queue for email.",
        ),
        (
            !std::path::Path::new("public/hot").exists(),
            "Exclude Vite's development public/hot file from the deployment.",
        ),
        (
            std::path::Path::new("public/build/manifest.json").is_file(),
            "Build frontend assets with npm run build.",
        ),
    ];
    let mut status = 0;
    for (passes, instruction) in checks {
        if !passes {
            console.line(instruction);
            status = 1;
        }
    }
    if status == 0 {
        console.line("Production settings passed. Test delivery and restore a backup in staging.");
    }
    status
}
