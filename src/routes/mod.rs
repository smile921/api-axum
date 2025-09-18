mod hello;
pub use hello::*;

use axum::Router;

pub fn app_route() -> Router {
    Router::new().merge(create_routes())
}
