
use std::net::SocketAddr;
use serde::Deserialize;
use serde::Serialize;
use std::sync::OnceLock;
static CONFIG: OnceLock<Settings> = OnceLock::new();
/// Config
#[derive(Debug, PartialEq,Clone, Serialize, Deserialize)]
pub struct Settings {
    pub server: Server,
    pub db: Db,
    pub global: Global
}
#[derive(Debug, PartialEq,Clone, Serialize, Deserialize)]
pub struct Global {
    pub debug: Option<bool>,
}
#[derive(Debug, PartialEq,Clone, Serialize, Deserialize)]
pub struct Server {
    pub host: String,
    pub port: usize
}
#[derive(Debug, PartialEq, Clone, Serialize, Deserialize)]
pub struct Db {
    pub url: String,
    pub max_conn: usize
}

impl Settings {
    /// 从 config/default.toml 加载
    // pub fn new() -> anyhow::Result<Self> {
    //     let content = std::fs::read_to_string("app.toml")?;
    //     Ok(toml::from_str(&content)?)
    // }
    /// 启动时调用一次，把配置写进全局
    pub fn init(path: &str) -> anyhow::Result<()> {
        let buf = std::fs::read_to_string(path)?;
        let cfg: Settings = toml::from_str(&buf)?;
        CONFIG.set(cfg).map_err(|_| anyhow::anyhow!("config already set"))?;
        Ok(())
    }

    /// 全局只读访问
    pub fn global() -> &'static Settings {
        CONFIG.get().expect("config not initialized")
    }

    /// 生成 SocketAddr 方便 axum 使用
    pub fn socket_addr(&self) -> SocketAddr {
        format!("{}:{}", self.server.host, self.server.port)
            .parse()
            .expect("invalid host:port")
    }
}
