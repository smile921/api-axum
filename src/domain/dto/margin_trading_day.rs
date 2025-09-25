use crate::domain::dto::user::UserAddDTO;
use crate::domain::pojo::sh_rzrq;
use crate::domain::table::margin_trading_day::MarginTradingDay;
use crate::util::password_encoder::PasswordEncoder;
use rbatis::object_id::ObjectId;
use rbdc::DateTime;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

#[derive(Serialize, Deserialize, Clone, Debug, ToSchema)]
pub struct MarginTradingDayAddDTO {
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

#[derive(Serialize, Deserialize, Clone, Debug, IntoParams)]
pub struct MarginTradingDayDTO {
    /// description = "开始日期",
    pub start: String,
    /// description = "结束日期",
    pub end: String,
}

impl From<MarginTradingDayAddDTO> for MarginTradingDay {
    fn from(arg: MarginTradingDayAddDTO) -> Self {
        MarginTradingDay {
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

impl From<MarginTradingDayAddDTO> for sh_rzrq::MarginTradingDay {
    fn from(arg: MarginTradingDayAddDTO) -> Self {
        sh_rzrq::MarginTradingDay {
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
