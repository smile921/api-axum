use axum::extract::Request;
use axum::response::IntoResponse;
use axum::Json;

use crate::context::CONTEXT;
use crate::domain::dto::user::UserEditDTO;
use crate::domain::dto::user::{UserAddDTO, UserPageDTO};
use crate::domain::vo::RespVO;
use crate::error_info;

pub async fn add(arg: Json<UserAddDTO>) -> impl IntoResponse {
    let vo = CONTEXT.user_service.add(&arg.0).await;
    RespVO::from_result(vo)
}

pub async fn page(arg: Json<UserPageDTO>) -> impl IntoResponse {
    let vo = CONTEXT.user_service.page(&arg.0).await;
    RespVO::from_result(vo)
}
