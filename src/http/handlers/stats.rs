use laravel::prelude::*;
use serde::Serialize;

use crate::models::message_count;
use crate::services::greeting_counter::GreetingCounter;

#[derive(Serialize)]
pub struct Stats {
    total_greetings: u64,
    total_messages: u64,
}

pub async fn show(counter: Inject<dyn GreetingCounter>) -> laravel::Result<Json<Stats>> {
    Ok(Json(Stats {
        total_greetings: counter.total().await?,
        total_messages: message_count().await?,
    }))
}
