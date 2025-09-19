use crate::context::CONTEXT;
use once_cell::sync::OnceCell; // 轻量，比 OnceLock 稳定版兼容好
use rbatis::RBatis;
use rbdc_sqlite::SqliteDriver;
use std::time::Duration;

pub type Db = RBatis;

static RB: OnceCell<Db> = OnceCell::new();

/// 启动时调用一次
pub async fn init_db() -> anyhow::Result<()> {
    let rb = RBatis::new();
    log::info!("start db init ...");
    use rbatis::RBatis;
    use rbdc_sqlite::SqliteConnectOptions;
    use rbdc_sqlite::SqliteDriver; // 驱动

    let opt = SqliteConnectOptions::default()
        .pragma("url", &CONTEXT.config.db.url)
        .pragma("foreign_keys", "OFF")
        .pragma("key", "password");
    //# -- SQLite 加密密码
    // rb.init_option::<SqliteDriver, _, _>(SqliteDriver {}, opt,pool)
    //     .map_err(|e| anyhow::anyhow!(e))?;
    let driver = prepare_driver(CONTEXT.config.db.url.clone());
    rb.init(driver, &CONTEXT.config.db.url)
        .map_err(|e| anyhow::anyhow!(e))?;
    RB.set(rb).map_err(|_| anyhow::anyhow!("db already init"))?;
    log::info!(" db {} inited ...", CONTEXT.config.db.url);
    Ok(())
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

/// 全局访问
pub fn db() -> &'static Db {
    RB.get().expect("db not init")
}
