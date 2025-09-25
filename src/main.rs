#![allow(unused_variables)]
#![allow(unused_imports)]
mod config;
mod context;
mod controller;
pub mod domain;
pub mod error;
pub mod proxy;
mod routes;
mod service;
pub mod util;

use anyhow::Result;
use axum::Router;
use config::db;
use config::settings::Settings;
use context::CONTEXT;
use routes::app_route;
use service::app_service;
use std::net::SocketAddr;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<()> {
    config::log::init_log();
    // 1. 启动阶段一次性初始化
    // Settings::init("app.toml")?;
    // let cfg = Settings::global();
    // db::init_db().await?;
    CONTEXT.init_database().await;
    let cfg = CONTEXT.config.clone();

    if cfg.debug() {
        println!("{cfg:#?}");
    }

    // 构建应用：合并 Swagger UI 服务和 API 路由
    let app: Router = app_route()
        .merge(app_service())
        .merge(controller::create_routes());

    // 定义绑定的地址
    let addr: SocketAddr = cfg.socket_addr();
    // println!("Listening on {}", addr);
    println!(
        "Swagger UI available at http://{host}:{port}/swagger-ui/",
        host = cfg.server.host,
        port = cfg.server.port
    );

    log::info!(
        "Serve: http://{}:{}",
        CONTEXT.config.server.host,
        CONTEXT.config.server.port
    );
    let listener = TcpListener::bind(addr).await.unwrap();
    // 启动服务器
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();
    CONTEXT.close_db().await;
    Ok(())
}

async fn shutdown_signal() {
    tokio::signal::ctrl_c()
        .await
        .expect("Failed to install CTRL+C signal handler");
    log::info!("Stopping server ... ");
}
