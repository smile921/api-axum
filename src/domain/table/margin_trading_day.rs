use rbatis::{crud, impl_select_page};
use rbdc::DateTime;
use serde::{Deserialize, Serialize};
/// 每日融资融券余额数据
#[derive(Debug, Clone, Serialize, Deserialize)]
// #[rbatis::table_name("margin_trading_day")] // 指定表名
pub struct MarginTradingDay {
    /// 融资余额（万元）
    pub margin_buy_balance: i64,
    /// 融券余额（万元）
    pub short_sell_balance: i64,
    /// 融券余量（万股）
    pub short_sell_volume: i64,
    /// 融资买入额（万元）
    pub margin_buy_amount: i64,
    /// 融资偿还额（万元）
    pub margin_repay_amount: i64,
    /// 融资融券余额（万元）
    pub total_balance: i64,
    /// 交易日期（yyyyMMdd）
    pub trade_date: String,
    /// 融券卖出量（万股）
    pub short_sell_qty: i64,
}

crud!(MarginTradingDay {}, "margin_trading_day"); // 自动生成 insert/update/delete/select_by_column...

impl_select_page!(MarginTradingDay{select_page()=>
    "` order by trade_date desc`"});
