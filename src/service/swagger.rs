use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

/// 定义 API 文档，使用 `utoipa` 自动生成 OpenAPI 文档
#[derive(OpenApi)]
#[openapi(paths(
    crate::routes::timestamp,
    crate::controller::rbac_user_controller::page,
    crate::controller::rbac_user_controller::add,
    crate::controller::sse_margin_trading_controller::sync,
))]
pub struct ApiDoc;

/// 配置并返回 Swagger UI 服务
pub fn swagger_service() -> SwaggerUi {
    SwaggerUi::new("/swagger-ui").url("/api-doc/openapi.json", ApiDoc::openapi())
}
