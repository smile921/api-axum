use serde::Deserialize;
use serde::Serialize;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::OnceLock;
static CONFIG: OnceLock<Settings> = OnceLock::new();
/// Config
#[derive(Debug, PartialEq, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub server: Server,
    pub db: Db,
    pub global: Global,
    pub log: Log,
    pub datetime_format: String,
    pub error_infos: Option<HashMap<String, String>>,
    pub errors: HashMap<String, String>,
}
#[derive(Debug, PartialEq, Clone, Serialize, Deserialize)]
pub struct Global {
    pub debug: Option<bool>,
}
#[derive(Debug, PartialEq, Clone, Serialize, Deserialize)]
pub struct Server {
    pub host: String,
    pub port: usize,
}
#[derive(Debug, PartialEq, Clone, Serialize, Deserialize)]
pub struct Db {
    pub url: String,
    pub max_conn: usize,
    pub pool_len: usize,
    pub pool_timeout: usize,
}

#[derive(Debug, PartialEq, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

#[derive(Debug, PartialEq, Clone, Serialize, Deserialize)]
pub struct Log {
    pub dir: String,
    pub rolling: String,
    pub pack_compress: String,
    pub keep_type: String,
    pub level: LogLevel,
    pub chan_len: Option<usize>,
}
impl Settings {
    /// 从 app.toml 加载
    pub fn new() -> anyhow::Result<Self> {
        let content = std::fs::read_to_string("app.toml")?;
        let settings =toml::from_str(&content)?;
        let settings = Self::init_infos(settings); // 传所有权
        Ok(settings)
    }

    pub fn default() -> Self {
        Self::new().expect("default settings is invalid")
    }
    /// 启动时调用一次，把配置写进全局
    pub fn init(path: &str) -> anyhow::Result<()> {
        let buf = std::fs::read_to_string(path)?;
        let cfg: Settings = toml::from_str(&buf)?;
        CONFIG
            .set(cfg)
            .map_err(|_| anyhow::anyhow!("config already set"))?;
        Ok(())
    }

    /// 全局只读访问
    // pub fn global() -> &'static Settings {
    //     CONFIG.get().expect("config not initialized")
    // }

    pub fn get_error_info(&self, code: &str) -> String {
        match self.errors.get(code) {
            None => match self.errors.get("-1") {
                None => "unknown error".to_string(),
                Some(v) => v.to_string(),
            },
            Some(v) => v.as_str().to_string(),
        }
    }

    pub fn init_infos(mut self) -> Self {
        self.error_infos = Some(HashMap::new());
        for (k, error) in &self.errors {
            let mut error = error.to_string();
            if error.contains(",") {
                error = error[0..error.find(",").unwrap()].to_string();
            }
            self.error_infos
                .as_mut()
                .unwrap()
                .insert(error, k.to_string());
        }
        self
    }
    /// 生成 SocketAddr 方便 axum 使用
    pub fn socket_addr(&self) -> SocketAddr {
        format!("{}:{}", self.server.host, self.server.port)
            .parse()
            .expect("invalid host:port")
    }
    pub fn debug(&self) -> bool {
        if self.global.debug == Some(true) {
            true
        } else {
            false
        }
    }



}

impl From<LogLevel> for log::LevelFilter {
    fn from(lvl: LogLevel) -> Self {
        match lvl {
            LogLevel::Trace => log::LevelFilter::Trace,
            LogLevel::Debug => log::LevelFilter::Debug,
            LogLevel::Info => log::LevelFilter::Info,
            LogLevel::Warn => log::LevelFilter::Warn,
            LogLevel::Error => log::LevelFilter::Error,
        }
    }
}
