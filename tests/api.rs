use app::models::WallMessage;
use app::services::greeter::{Greeter, Lang};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_reports_laravels_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

#[laravel::test]
async fn stats_report_greetings_and_wall_messages(app: Application) -> laravel::Result<()> {
    create!(WallMessage {
        name: "Ayşe",
        lang: Lang::Tr,
        message: "Selam!",
    })
    .await?;

    app.get("/hello/Ali").await.assert_ok();
    app.get("/hello/tr/Veli").await.assert_ok();

    app.get("/api/stats")
        .await
        .assert_ok()
        .assert_json(json!({ "total_greetings": 2, "total_messages": 1 }));

    Ok(())
}

#[laravel::test]
async fn handlers_greet_through_the_container_greeter(app: Application) {
    let greeter = app.swap(Greeter::default());

    app.get("/hello/Ali").await.assert_ok();
    app.get("/hello/en/Veli").await.assert_ok();
    app.get("/hello/de/Hans").await.assert_not_found();

    assert_eq!(greeter.total(), 2);
}
