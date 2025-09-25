use crate::context::CONTEXT;
use crate::domain::dto::margin_trading_day::MarginTradingDayDTO;
use crate::domain::vo::RespVO;
use crate::service::sse_margin::SseMargin;
use axum::extract::Query;
use axum::response::IntoResponse;
use axum::Json;

/// 请求sse api 解析响应数据，插入数据库：返回 "插入记录行数"
#[utoipa::path(
    get,
    path = "/admin/sse/margin/trading/sync",
    // request_body = MarginTradingDayDTO, // JSON 请求体
    params(MarginTradingDayDTO),          // ← 查询参数定义
    responses( (status = OK , body = RespVO<String>) ) // 插入行数
)]
pub async fn sync(Query(arg): Query<MarginTradingDayDTO>) -> impl IntoResponse {
    // let service = CONTEXT.sse_margin_service;
    let vo = SseMargin::fetch_rzrq(arg.start.as_str(), arg.end.as_str()).await;

    RespVO::<String> {
        code: Some("200".into()),
        msg: Some("".into()),
        data: None,
    }
}
