// Cargo.toml 中需要
// [dependencies]
// serde = { version = "1.0", features = ["derive"] }
// serde_json = "1.0"

use serde::{Deserialize, Serialize};

/// 最外层 jsonp 包裹的对象
#[derive(Debug,Clone, Serialize, Deserialize)]
pub struct JsonpResponse {
    #[serde(rename = "actionErrors")]
    pub action_errors: Vec<String>,
    #[serde(rename = "actionMessages")]
    pub action_messages: Vec<String>,
    #[serde(rename = "fieldErrors")]
    pub field_errors: serde_json::Value,
    #[serde(rename = "isPagination")]
    pub is_pagination: String,
    #[serde(rename = "jsonCallBack")]
    pub json_callback: String,
    pub locale: String,
    #[serde(rename = "pageHelp")]
    pub page_help: PageHelp,
    #[serde(rename = "pageNo")]
    pub page_no: Option<serde_json::Value>,
    #[serde(rename = "pageSize")]
    pub page_size: Option<serde_json::Value>,
    #[serde(rename = "queryDate")]
    pub query_date: String,
    pub result: Vec<MarginTradingDay>,
    #[serde(rename = "securityCode")]
    pub security_code: String,
    #[serde(rename = "sqlId")]
    pub sql_id: String,
    pub texts: Option<serde_json::Value>,
    #[serde(rename = "type")]
    pub response_type: String,
    #[serde(rename = "validateCode")]
    pub validate_code: String,
}

/// 分页信息
#[derive(Debug, Clone,Serialize, Deserialize)]
pub struct PageHelp {
    #[serde(rename = "beginPage")]
    pub begin_page: i32,
    #[serde(rename = "cacheSize")]
    pub cache_size: i32,
    pub data: Vec<MarginTradingDay>,
    #[serde(rename = "endDate")]
    pub end_date: Option<serde_json::Value>,
    #[serde(rename = "endPage")]
    pub end_page: i32,
    #[serde(rename = "objectResult")]
    pub object_result: Option<serde_json::Value>,
    #[serde(rename = "pageCount")]
    pub page_count: i32,
    #[serde(rename = "pageNo")]
    pub page_no: i32,
    #[serde(rename = "pageSize")]
    pub page_size: i32,
    #[serde(rename = "pageSizeWithOutLimit")]
    pub page_size_without_limit: i32,
    #[serde(rename = "searchDate")]
    pub search_date: Option<serde_json::Value>,
    pub sort: Option<serde_json::Value>,
    #[serde(rename = "startDate")]
    pub start_date: Option<serde_json::Value>,
    pub total: i32,
}

/// 每日融资融券余额数据
#[derive(Debug, Clone,Serialize, Deserialize)]
pub struct MarginTradingDay {
    /// 融资余额（万元）
    #[serde(rename = "rzye")]
    pub margin_buy_balance: i64,
    /// 融券余额（万元）
    #[serde(rename = "rqylje")]
    pub short_sell_balance: i64,
    /// 融券余量（万股）
    #[serde(rename = "rqyl")]
    pub short_sell_volume: i64,
    /// 融资买入额（万元）
    #[serde(rename = "rzmre")]
    pub margin_buy_amount: i64,
    /// 融资偿还额（万元）
    #[serde(rename = "rzche")]
    pub margin_repay_amount: i64,
    /// 融资融券余额（万元）
    #[serde(rename = "rzrqjyzl")]
    pub total_balance: i64,
    /// 交易日期（yyyyMMdd）
    #[serde(rename = "opDate")]
    pub trade_date: String,
    /// 融券卖出量（万股）
    #[serde(rename = "rqmcl")]
    pub short_sell_qty: i64,
}

#[test]
fn pare_jsonp_test() -> Result<(), Box<dyn std::error::Error>> {
        // 1. 模拟拿到的 jsonp 响应字符串
        let jsonp = include_str!("../../resource/2025-09-24T33708.json"); // 也可以直接放字面量

        // 2. 去掉 jsonp 包裹，取出纯 json
        let json_start = jsonp.find('{').ok_or("找不到 JSON 起始位置")?;
        let json_end   = jsonp.rfind('}').ok_or("找不到 JSON 结束位置")? + 1;
        let json_str   = &jsonp[json_start..json_end];

        // 3. 反序列化
        let resp: JsonpResponse = serde_json::from_str(json_str)?;

        // 4. 验一下数据
        println!("callback名称: {}", resp.json_callback);
        println!("共 {} 条记录", resp.result.len());
        println!("最新一天数据: {:#?}", resp.result.first().unwrap());

        Ok(())

}