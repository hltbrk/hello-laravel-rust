use laravel::prelude::*;

use crate::http::handlers::{greetings, wall_messages};

pub fn routes(route: &mut Router) {
    route.get("/", greetings::home);
    route.get("/hello", greetings::index);
    route.get("/hello/{name}", greetings::show);
    route.get("/hello/{lang}/{name}", greetings::show_localized);
    route.get("/wall", wall_messages::index);
    route.post("/wall", wall_messages::store);

    route.fallback(async || laravel::abort(404));
}
