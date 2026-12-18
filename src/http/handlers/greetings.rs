use laravel::prelude::*;

use crate::http::handlers::{stats, wall_messages};
use crate::services::greeter::Lang;
use crate::services::greeting_counter::GreetingCounter;

pub async fn home() -> laravel::Result<String> {
    let pages = [
        route!(index)?,
        route!(show, "Ali")?,
        route!(show_localized, "tr", "Ali")?,
        route!(show_localized, "en", "Ali")?,
        route!(wall_messages::index)?,
        route!(stats::show)?,
    ];

    Ok(format!("Pages:\n{}\n", pages.join("\n")))
}

pub async fn index() -> &'static str {
    "Hello World"
}

pub async fn show(counter: Inject<dyn GreetingCounter>, Params(name): Params<String>) -> laravel::Result<String> {
    let lang = laravel::context::get("locale").unwrap_or(Lang::En);

    tracing::info!(name, "Greeting someone");
    counter.increment().await?;

    Ok(lang.greet(&name))
}

pub async fn show_localized(
    counter: Inject<dyn GreetingCounter>,
    Params((lang, name)): Params<(Lang, String)>,
) -> laravel::Result<String> {
    counter.increment().await?;

    Ok(lang.greet(&name))
}
