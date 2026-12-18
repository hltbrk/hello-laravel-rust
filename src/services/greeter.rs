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
