use app::services::greeter::Lang;
use app::services::greeting_counter::{GreetingCounter, MemoryCounter};

#[laravel::test]
fn each_language_has_its_own_greeting() {
    assert_eq!(Lang::Tr.greet("Ali"), "Merhaba, Ali!");
    assert_eq!(Lang::En.greet("Ali"), "Hello, Ali!");
}

#[laravel::test]
async fn the_memory_counter_counts_every_increment() -> laravel::Result<()> {
    let counter = MemoryCounter::default();

    counter.increment().await?;
    counter.increment().await?;

    assert_eq!(counter.total().await?, 2);

    Ok(())
}
