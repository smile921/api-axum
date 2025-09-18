use axum;
use axum::{routing::get, Router};
use tokio::net::TcpListener;

use std::net::SocketAddr;

async fn hello() -> &'static str {
    "Hello, World!"
}

#[tokio::main]
async fn main() {
    // 初始化路由
    let app = Router::new().route("/", get(hello));

    // 定义绑定的地址
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Listening on {}", addr);
    let listener = TcpListener::bind(addr).await.unwrap();
    println!("listening on http://127.0.0.1:3000");
    // 启动服务器
    axum::serve(listener, app).await.unwrap();
}
