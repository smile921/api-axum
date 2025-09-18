use axum::{
    routing::{get, MethodRouter},
    Router,
};
use std::net::SocketAddr;
use tokio::net::TcpListener;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[utoipa::path(
    get,
    path = "/",
    responses(
        (status = 200, description = "成功", body = String)
    )
)]
async fn hello() -> &'static str {
    "Hello, World!"
}

#[derive(OpenApi)]
#[openapi(paths(hello))]
struct ApiDoc;

#[tokio::main]
async fn main() {
    // 构建 Swagger 路由
    let swagger: MethodRouter = SwaggerUi::new("/swagger-ui")
        .url("/api-doc/openapi.json", ApiDoc::openapi())
        .into_route();

    // 构建应用：在 /swagger-ui 下嵌套 swagger UI 路由
    let app = Router::new()
        .route("/swagger-ui/*rest", swagger)
        .route("/", get(hello));

    // 定义绑定的地址
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Listening on {}", addr);
    println!("Swagger UI available at http://127.0.0.1:3000/swagger-ui/");

    let listener = TcpListener::bind(addr).await.unwrap();

    // 启动服务器
    axum::serve(listener, app).await.unwrap();
}
