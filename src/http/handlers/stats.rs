use laravel::prelude::*;
use serde::Serialize;

use crate::models::message_count;
use crate::services::greeter::Greeter;

#[derive(Serialize)]
pub struct Stats {
    total_greetings: u64,
    total_messages: u64,
}

pub async fn show(greeter: Inject<Greeter>) -> laravel::Result<Json<Stats>> {
    Ok(Json(Stats {
        total_greetings: greeter.total(),
        total_messages: message_count().await?,
    }))
}
