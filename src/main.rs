mod routes;
mod service;
use axum::Router;
use routes::app_route;
use service::app_service;
use std::net::SocketAddr;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    // 构建应用：合并 Swagger UI 服务和 API 路由
    let app: Router = app_route().merge(app_service());
    // 定义绑定的地址
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Listening on {}", addr);
    println!("Swagger UI available at http://127.0.0.1:3000/swagger-ui/");

    let listener = TcpListener::bind(addr).await.unwrap();
    // 启动服务器
    axum::serve(listener, app).await.unwrap();
}
