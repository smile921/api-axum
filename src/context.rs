use std::sync::{Arc, LazyLock};
// use std::time::Duration;
use crate::config::settings::Settings;

/// Service CONTEXT
pub static CONTEXT: LazyLock<ServiceContext> = LazyLock::new(|| ServiceContext::default());

pub struct ServiceContext {
    pub config: Settings,
}

impl ServiceContext {
    /// init database pool
    pub async fn init_database(&self) {
        log::info!("db init ({})...", self.config.db.url);
        //include auto choose driver struct by 'config.db_url'
    }
}

impl Default for ServiceContext {
    fn default() -> Self {
        let config = Settings::default();
        ServiceContext { config }
    }
}
