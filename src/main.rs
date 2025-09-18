mod routes;
mod service;
mod config;
use axum::Router;
use routes::app_route;
use service::app_service;
use std::net::SocketAddr;
use tokio::net::TcpListener;
use config::settings::Settings;
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()>{
    // 1. 启动阶段一次性初始化
    Settings::init("app.toml")?;
    let cfg = Settings::global();
    match cfg.global.debug {
        Some(debug) => {
            if debug {
                println!("{cfg:#?}");
            }
        },
        None => {
            //
        }
    }
    // 构建应用：合并 Swagger UI 服务和 API 路由
    let app: Router = app_route().merge(app_service());

    // 定义绑定的地址
    let addr:SocketAddr = cfg.socket_addr();
    println!("Listening on {}", addr);
    println!("Swagger UI available at http://{host}:{port}/swagger-ui/",host = cfg.server.host, port = cfg.server.port);

    let listener = TcpListener::bind(addr).await.unwrap();
    // 启动服务器
    axum::serve(listener, app).await.unwrap();
    Ok(())
}
