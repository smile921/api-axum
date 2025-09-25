use crate::context::CONTEXT;
use crate::domain::dto::margin_trading_day::MarginTradingDayAddDTO;
use crate::domain::pojo::sh_rzrq;
use crate::domain::pojo::sh_rzrq::JsonpResponse;
use crate::proxy::sse_client;
use crate::proxy::sse_client::SseRzrqQuery;
use crate::service::margin_trading_day_service;
use std::time::{SystemTime, UNIX_EPOCH};

use sh_rzrq::MarginTradingDay as Entity;

impl From<Entity> for MarginTradingDayAddDTO {
    fn from(arg: Entity) -> Self {
        MarginTradingDayAddDTO {
            // 按字段一一映射
            margin_buy_amount: arg.margin_buy_amount,
            margin_buy_balance: arg.margin_buy_balance,
            margin_repay_amount: arg.margin_repay_amount,
            short_sell_balance: arg.short_sell_balance,
            short_sell_qty: arg.short_sell_qty,
            short_sell_volume: arg.short_sell_volume,
            total_balance: arg.total_balance,
            trade_date: arg.trade_date.to_string(),
        }
    }
}
pub struct SseMargin {}

impl SseMargin {
    pub async fn fetch_rzrq(begin: &str, end: &str) -> () {
        let client = sse_client::SseClient::new();
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis();
        let query = SseRzrqQuery {
            stock_code: None,
            begin_date: begin,
            end_date: end,
            page_no: 1,
            page_size: 260,
            ts,
        };
        let json = client.common_soa_query(query).await.unwrap();

        let resp: JsonpResponse = serde_json::from_str(json.as_str()).unwrap();
        log::info!(
            "callback名称: {},共 {} 条记录,最新一天数据: {:#?}",
            resp.json_callback,
            resp.result.len(),
            resp.result.first().unwrap()
        );
        if resp.result.is_empty() {
            log::info!("未查询到数据")
        } else {
            let data: Vec<sh_rzrq::MarginTradingDay> = resp.result;
            let dto_vec: Vec<MarginTradingDayAddDTO> =
                data.into_iter().map(|ele| ele.into()).collect();
            let dto_ref = dto_vec.as_slice().iter().collect();
            let rows = CONTEXT.margin_trading_day_service.addVec(dto_ref).await;
            log::info!("sync data {:#?}", rows);
        }
    }
}
