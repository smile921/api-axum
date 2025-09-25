use crate::context::CONTEXT;
use crate::domain::dto::margin_trading_day::MarginTradingDayAddDTO;
use crate::domain::table::margin_trading_day::MarginTradingDay;
use crate::error::{Error, Result};
use crate::{error_info, pool};
use futures::future;
use rbatis::page::{Page, PageRequest};
use rbatis::rbdc::DateTime;
use rbs::value;
use std::time::Duration;
const CACHE_KEY_RETRY: &'static str = "login:login_retry";

///Background User Service
pub struct MarginTradingDayService {}

impl MarginTradingDayService {
    // pub async fn page(&self, arg: &UserPageDTO) -> Result<Page<UserVO>> {
    //     let user_page: Page<User> = MarginTradingDay::select_page(
    //         pool!(),
    //         &PageRequest::from(arg),
    //         arg.name.as_deref().unwrap_or_default(),
    //     )
    //     .await?;
    //     let page = Page::<UserVO>::from(user_page);
    //     Ok(page)
    // }

    pub async fn find_by_trade_date(&self, trade_date: &str) -> Result<Option<MarginTradingDay>> {
        // MarginTradingDay::select_by_map().await?;
        Ok(
            MarginTradingDay::select_by_map(pool!(), value! {"trade_date": trade_date})
                .await?
                .into_iter()
                .next(),
        )
    }
    pub async fn add(&self, arg: &MarginTradingDayAddDTO) -> Result<u64> {
        let margin_trading_day: MarginTradingDay = arg.clone().into();
        let msg: String = error_info!("trade_date_empty").unwrap().to_string();
        if arg.trade_date.is_empty() {
            return Err(Error::from(msg));
        }
        let old_margin = self.find_by_trade_date(arg.trade_date.as_str()).await?;
        if old_margin.is_some() {
            let msg = format!("{}融资融券数据已存在!", arg.trade_date);
            return Ok(0);
        }
        log::info!(
            "insert margin trading day {}",
            margin_trading_day.trade_date
        );
        let row = MarginTradingDay::insert(pool!(), &margin_trading_day)
            .await?
            .rows_affected;
        Ok(row)
    }

    pub async fn addVec(&self, arg: Vec<&MarginTradingDayAddDTO>) -> Result<Vec<u64>> {
        // arg.into_iter().map(|arg| self.add(arg)).collect()
        // 并发执行，失败即短路
        let results: Vec<u64> =
            future::try_join_all(arg.into_iter().map(|dto| self.add(dto))).await?;
        Ok(results)
    }
}
