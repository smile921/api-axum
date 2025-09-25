use axum::extract::{Query, Request};
use axum::response::IntoResponse;
use axum::Json;

use crate::context::CONTEXT;
use crate::domain::dto::user::UserEditDTO;
use crate::domain::dto::user::{UserAddDTO, UserPageDTO};
use crate::domain::vo::user::UserVO;
use crate::domain::vo::RespVO;
use crate::error::Error;
use crate::error_info;
use rbatis::page::{Page, PageRequest};

/// 新增user：返回 "插入记录行数"
#[utoipa::path(
    post,
    path = "/admin/user",
    request_body = UserAddDTO, // JSON 请求体
    responses( (status = OK , body = RespVO<u64>) ) // 插入行数
)]
pub async fn add(arg: Json<UserAddDTO>) -> impl IntoResponse {
    let vo = CONTEXT.user_service.add(&arg.0).await;
    RespVO::from_result(vo)
}

/// 用户信息分页查询：返回 "user表用户列表"
#[utoipa::path(
    get,
    path = "/admin/user",
    params(UserPageDTO),
    responses(
        (status = OK, description = "成功", body = RespVO<UserVO>,)
    )
)]
pub async fn page(Query(req): Query<UserPageDTO>) -> impl IntoResponse {
    let vo: Result<Page<UserVO>, Error> = CONTEXT.user_service.page(&req).await;
    RespVO::from_result(vo)
}
