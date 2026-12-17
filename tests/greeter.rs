use app::services::greeter::{Greeter, Lang};

#[laravel::test]
fn each_language_has_its_own_greeting() {
    assert_eq!(Lang::Tr.greet("Ali"), "Merhaba, Ali!");
    assert_eq!(Lang::En.greet("Ali"), "Hello, Ali!");
}

#[laravel::test]
fn the_greeter_counts_every_greeting() {
    let greeter = Greeter::default();

    assert_eq!(greeter.greet(Lang::Tr, "Ali"), "Merhaba, Ali!");
    assert_eq!(greeter.greet(Lang::En, "Veli"), "Hello, Veli!");

    assert_eq!(greeter.total(), 2);
}
