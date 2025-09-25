use std::time::{SystemTime, UNIX_EPOCH};
use api_axum::proxy::sse_client::SseRzrqQuery;
use crate::context::CONTEXT;
use crate::domain::dto::margin_trading_day::MarginTradingDayAddDTO;
use crate::proxy::sse_client;
use crate::service::margin_trading_day_service;
use crate::domain::pojo::sh_rzrq;
use crate::domain::pojo::sh_rzrq::JsonpResponse;

pub struct SseMargin {}

impl SseMargin {
    pub async fn fetch_rzrq(begin:&str,end:&str) -> (){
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
        log::info!("callback名称: {},共 {} 条记录,最新一天数据: {:#?}",
            resp.json_callback,
            resp.result.len(),
            resp.result.first().unwrap());
        if resp.result.is_empty() {
            log::info!("未查询到数据")
        } else {
            let data:Vec<sh_rzrq::MarginTradingDay> = resp.result;
            let dtoVec:Vec<MarginTradingDayAddDTO> =  data.into_iter().map(MarginTradingDayAddDTO::from).collect();
            let rows = CONTEXT.margin_trading_day_service.addVec(dtoVec).await;
            log::info!("sync data {:#?}",rows);
        }

    }
}