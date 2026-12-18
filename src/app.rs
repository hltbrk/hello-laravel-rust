use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, detect_locale, example_middleware};
use crate::models::User;
use crate::routes;
use crate::services::greeting_counter::GreetingCounter;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            // Behind Coolify's proxy, which terminates TLS and whose address Docker assigns
            middleware.trust_proxies(["*"]);
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware)
                    .append(detect_locale);
            });
        })
        .booted(async |app| {
            // Fail fast: greetings can't be counted without Redis, so don't serve or run commands without it
            app.resolve::<dyn GreetingCounter>()
                .await?
                .total()
                .await
                .context("the greeting counter can't reach its store (is Redis running?)")?;

            Ok(())
        })
}

pub fn create() -> Application {
    configure().create()
}
