use axum::{routing::get, Router};
// use utoipa::OpenApi;

/// 示例 API 处理器：返回 "Hello, World!"
#[utoipa::path(
    get,
    path = "/",
    responses(
        (status = 200, description = "成功", body = String)
    )
)]
pub async fn hello() -> &'static str {
    "Hello, World!"
}

/// 构建 API 路由集合
pub fn create_routes() -> Router {
    Router::new().route("/", get(hello))
}
