use axum::response::{IntoResponse, Response};
use axum::Router;
use axum::routing::{get, post};
use serde::de::DeserializeOwned;
use serde::Serialize;
use crate::domain::vo::RespVO;

pub mod rbac_user_controller;


impl<T: Serialize + DeserializeOwned> IntoResponse for RespVO<T> {
    fn into_response(self) -> Response {
        axum::Json(self).into_response()
    }
}

pub fn create_routes() -> Router {
    Router::new()
        .route("/admin/user", get(rbac_user_controller::page))
        .route("/admin/user", post(rbac_user_controller::add))
}
