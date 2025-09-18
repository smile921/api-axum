use axum::{routing::get, Router, Server};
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

    // 启动服务器
    Server::bind(&addr)
        .serve(app.into_make_service())
        .await
        .unwrap();
}
