pub mod margin_trading_day_service;
mod swagger;
pub mod user_service;
pub mod sse_margin;

pub use swagger::swagger_service;
// pub use swagger::ApiDoc;
use axum::Router;

pub fn app_service() -> Router {
    Router::new().merge(swagger_service())
}
