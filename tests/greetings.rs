use laravel::testing::prelude::*;

#[laravel::test]
async fn greetings_use_the_language_in_the_url(app: Application) {
    app.get("/hello/tr/Ali").await.assert_ok().assert_see("Merhaba, Ali!");
    app.get("/hello/en/Ali").await.assert_ok().assert_see("Hello, Ali!");
}

#[laravel::test]
async fn unsupported_languages_are_not_found(app: Application) {
    app.get("/hello/de/ali").await.assert_not_found();
}

#[laravel::test]
async fn greetings_follow_the_accept_language_header(app: Application) {
    app.get("/hello/Ali")
        .header("accept-language", "tr-TR,tr;q=0.9")
        .await
        .assert_see("Merhaba, Ali!");

    app.get("/hello/Ali").await.assert_see("Hello, Ali!");
}
