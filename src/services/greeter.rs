use std::sync::atomic::{AtomicU64, Ordering};

use laravel::container::singleton;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    Tr,
    En,
}

impl Lang {
    pub fn greet(self, name: &str) -> String {
        match self {
            Lang::Tr => format!("Merhaba, {name}!"),
            Lang::En => format!("Hello, {name}!"),
        }
    }
}

#[derive(Default)]
pub struct Greeter {
    greetings: AtomicU64,
}

#[singleton]
async fn greeter() -> laravel::Result<Greeter> {
    tracing::info!("Greeter built");

    Ok(Greeter::default())
}

impl Greeter {
    pub fn greet(&self, lang: Lang, name: &str) -> String {
        self.greetings.fetch_add(1, Ordering::Relaxed);

        lang.greet(name)
    }

    pub fn total(&self) -> u64 {
        self.greetings.load(Ordering::Relaxed)
    }
}
