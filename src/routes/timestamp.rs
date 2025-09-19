use axum::{routing::get, Router};
use rbdc::DateTime;
// use utoipa::OpenApi;

/// 示例 API 处理器：返回 "服务器系统时间戳"
#[utoipa::path(
    get,
    path = "/timestamp",
    responses(
        (status = 200, description = "成功", body = String)
    )
)]
pub async fn timestamp() -> String {
    let now = DateTime::now();
    let ts = format!("{}", now.unix_timestamp_nano(),);
    ts
}

/// 构建 API 路由集合
pub fn create_routes() -> Router {
    Router::new().route("/timestamp", get(timestamp))
}
