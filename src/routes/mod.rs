mod timestamp;
pub use timestamp::__path_timestamp;
pub use timestamp::create_routes;
pub use timestamp::timestamp;

use axum::Router;

pub fn app_route() -> Router {
    Router::new().merge(create_routes())
}
