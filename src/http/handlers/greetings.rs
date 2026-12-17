use laravel::prelude::*;

use crate::http::handlers::{stats, wall_messages};
use crate::services::greeter::{Greeter, Lang};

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

pub async fn show(greeter: Inject<Greeter>, Params(name): Params<String>) -> String {
    let lang = laravel::context::get("locale").unwrap_or(Lang::En);

    tracing::info!(name, "Greeting someone");

    greeter.greet(lang, &name)
}

pub async fn show_localized(greeter: Inject<Greeter>, Params((lang, name)): Params<(Lang, String)>) -> String {
    greeter.greet(lang, &name)
}
