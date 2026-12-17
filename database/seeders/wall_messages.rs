use laravel::db::seeder;
use laravel::model::create;

use crate::models::WallMessage;
use crate::services::greeter::Lang;

#[seeder]
pub async fn wall_messages() -> laravel::Result<()> {
    create!(WallMessage {
        name: "Ayşe",
        lang: Lang::Tr,
        message: "Duvara ilk selamı ben bırakıyorum!",
    })
    .await?;

    create!(WallMessage {
        name: "John",
        lang: Lang::En,
        message: "Greetings from the other side of the wall.",
    })
    .await?;

    let count = WallMessage::query().count().await?;
    let turkish = WallMessage::query()
        .filter(WallMessage::lang.eq(Lang::Tr))
        .count()
        .await?;

    tracing::info!(count, turkish, "Wall seeded");

    Ok(())
}
