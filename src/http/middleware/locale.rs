use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::services::greeter::Lang;

#[middleware]
pub async fn detect_locale(request: Request, next: Next) -> Response {
    let locale = match request.header("accept-language") {
        Some(header) if header.starts_with("tr") => Lang::Tr,
        _ => Lang::En,
    };

    laravel::context::add("locale", locale);

    next.run(request).await
}
