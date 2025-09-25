use rbatis::intercept_log::LogInterceptor;
use rbdc::pool::Pool;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock};
use std::time::Duration;
// use std::time::Duration;
use crate::config::settings::Settings;
use crate::service::user_service::UserService;
use rbatis::RBatis;
use crate::domain::pojo::sh_rzrq::MarginTradingDay;
use crate::service::margin_trading_day_service::MarginTradingDayService;
use crate::service::sse_margin::SseMargin;

/// Service CONTEXT
pub static CONTEXT: LazyLock<ServiceContext> = LazyLock::new(|| ServiceContext::default());

#[macro_export]
macro_rules! pool {
    () => {
        &$crate::context::CONTEXT.rb
    };
}

#[macro_export]
macro_rules! error_info {
    ($code: expr) => {
        $crate::context::CONTEXT.config.errors.get($code)
    };
}

pub struct ServiceContext {
    pub config: Settings,
    pub user_service: UserService,
    pub margin_trading_day_service: MarginTradingDayService,
    pub sse_margin_service: SseMargin,
    pub rb: RBatis,
}

impl ServiceContext {
    /// init database pool
    pub async fn init_database(&self) {
        log::info!("db init ({})...", self.config.db.url);
        let driver = Self::prepare_driver(self.config.db.url.clone());
        self.rb
            .link(driver, &self.config.db.url)
            .await
            .expect("[abs_admin] rbatis pool init fail!");
        // self.rb.intercepts.push(Arc::new(SysTrashService::new()));
        let pool = self.rb.get_pool().unwrap();
        //level
        self.rb
            .get_intercept::<LogInterceptor>()
            .expect("rbatis LogInterceptor init fail!")
            .set_level_filter(log::max_level());
        //max connections
        pool.set_max_open_conns(self.config.db.pool_len as u64)
            .await;
        //max timeout
        pool.set_timeout(Some(Duration::from_secs(
            self.config.db.pool_timeout as u64,
        )))
        .await;
        log::info!(
            "[abs_admin] rbatis pool init success! pool state = {}",
            self.rb.get_pool().expect("pool not init!").state().await
        )
    }

    pub fn prepare_driver(db_url: String) -> Box<dyn rbdc::db::Driver> {
        let driver: Box<dyn rbdc::db::Driver> = match db_url.split("://").next() {
            Some("mysql") => Box::new(rbdc_mysql::driver::MysqlDriver {}),
            Some("postgres") => Box::new(rbdc_pg::driver::PgDriver {}),
            Some("sqlite") => Box::new(rbdc_sqlite::driver::SqliteDriver {}),
            _ => panic!("Unsupported database scheme"),
        };
        driver
    }

    pub async fn close_db(&self) {
        // ✅ 获取内部连接池并关闭
        match self.rb.get_pool() {
            Ok(pool) => {
                pool.get().await.unwrap().close().await;
                println!("✅ SQLite 或者其它数据库连接池已优雅关闭");
            }
            Err(e) => {
                eprintln!("⚠️ 获取连接池失败：{}", e);
            }
        }
    }
}

impl Default for ServiceContext {
    fn default() -> Self {
        let config = Settings::default();
        ServiceContext {
            rb: {
                let rb = RBatis::new();
                rb
            },
            user_service: UserService {},
            margin_trading_day_service: MarginTradingDayService {},
            sse_margin_service: SseMargin {},
            config,
        }
    }
}
