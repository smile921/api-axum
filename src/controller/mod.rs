use crate::domain::vo::RespVO;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::Router;
use serde::de::DeserializeOwned;
use serde::Serialize;

pub mod rbac_user_controller;
pub mod sse_margin_trading_controller;

impl<T: Serialize + DeserializeOwned> IntoResponse for RespVO<T> {
    fn into_response(self) -> Response {
        axum::Json(self).into_response()
    }
}

pub fn create_routes() -> Router {
    Router::new()
        .route("/admin/user", get(rbac_user_controller::page))
        .route("/admin/user", post(rbac_user_controller::add))
        .route(
            "/admin/sse/margin/trading/sync",
            get(sse_margin_trading_controller::sync),
        )
}
