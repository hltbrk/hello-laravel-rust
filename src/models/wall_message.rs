use laravel::model::model;
use laravel::time::Timestamp;

use crate::services::greeter::Lang;

#[model]
pub struct WallMessage {
    pub id: u64,
    pub name: String,
    pub lang: Lang,
    pub message: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[laravel::once]
pub async fn message_count() -> laravel::Result<u64> {
    WallMessage::query().count().await
}
