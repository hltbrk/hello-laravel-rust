use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{WallMessage, message_count};
use crate::services::greeter::Lang;
use crate::services::greeting_counter::GreetingCounter;

#[derive(Serialize)]
pub struct WallCard {
    #[serde(flatten)]
    message: WallMessage,
    greeting: String,
}

#[laravel::input(fills = WallMessage)]
#[validate(anyone)]
pub struct NewWallMessage {
    #[validate(required, max_length(50))]
    name: String,
    #[validate(required)]
    lang: Lang,
    #[validate(required, max_length(280))]
    message: String,
}

pub async fn index() -> laravel::Result<Page> {
    let messages: Vec<WallCard> = WallMessage::query()
        .latest(WallMessage::created_at)
        .order_by(WallMessage::id.desc())
        .limit(50)
        .get()
        .await?
        .into_iter()
        .map(|message| WallCard {
            greeting: message.lang.greet(&message.name),
            message,
        })
        .collect();

    let total = message_count().await?;

    head::merge(Head::new().title("Selam Duvarı"));

    Ok(inertia::render(
        "Wall/Index",
        props! { messages, messageCount => total },
    ))
}

pub async fn store(
    counter: Inject<dyn GreetingCounter>,
    Valid(input): Valid<NewWallMessage>,
) -> laravel::Result<Redirect> {
    counter.increment().await?;
    let toast = input.lang.greet(&input.name);

    create!(WallMessage { ..input }).await?;

    inertia::flash("toast", toast)?;

    Ok(Redirect::back())
}
