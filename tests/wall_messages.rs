use app::models::WallMessage;
use app::services::greeter::Lang;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_wall_lists_messages_with_their_greeting(app: Application) -> laravel::Result<()> {
    create!(WallMessage {
        name: "Ayşe",
        lang: Lang::Tr,
        message: "Selam!",
    })
    .await?;

    app.get("/wall")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Wall/Index")
        .has_count("messages", 1)
        .equals("messages.0.greeting", "Merhaba, Ayşe!")
        .equals("messageCount", 1)
        .equals("totalMessages", 1);

    Ok(())
}

#[laravel::test]
async fn an_empty_form_is_sent_back_with_errors(app: Application) {
    app.post("/wall")
        .from("/wall")
        .form([("name", ""), ("lang", "tr"), ("message", "")])
        .await
        .assert_redirect_back_with_errors(&["name", "message"]);

    app.assert_database_empty("wall_messages").await;
}

#[laravel::test]
async fn unsupported_languages_are_rejected(app: Application) {
    app.post("/wall")
        .from("/wall")
        .form([("name", "Hans"), ("lang", "de"), ("message", "Hallo!")])
        .await
        .assert_invalid(&["lang"])
        .assert_valid(&["name", "message"]);

    app.assert_database_empty("wall_messages").await;
}

#[laravel::test]
async fn a_valid_form_adds_a_message_and_flashes_the_greeting(app: Application) {
    app.post("/wall")
        .from("/wall")
        .form([("name", "Zeynep"), ("lang", "tr"), ("message", "Herkese selamlar!")])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("Wall/Index")
        .flash("toast", "Merhaba, Zeynep!")
        .equals("messages.0.name", "Zeynep");

    app.assert_database_has(
        "wall_messages",
        json!({ "name": "Zeynep", "lang": "tr", "message": "Herkese selamlar!" }),
    )
    .await;
}
