use crate::routes::items::item_routes;
use axum::routing::get;
use tower_service::Service;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use worker::*;

pub mod error;
pub mod routes;

#[derive(OpenApi)]
#[openapi(
    tags((name = "items", description = "Item management"))
)]
struct ApiDoc;

async fn scalar_ui() -> axum::response::Html<&'static str> {
    axum::response::Html(
        r#"<!doctype html>
<html>
  <head>
    <title>API Reference</title>
    <meta charset="utf-8" />
    <meta
      name="viewport"
      content="width=device-width, initial-scale=1" />
  </head>
  <body>
    <script
      id="api-reference"
      data-url="/api-docs/openapi.json"></script>
    <script src="https://cdn.jsdelivr.net/npm/@scalar/api-reference"></script>
  </body>
</html>"#,
    )
}

fn router() -> axum::Router {
    let (router, api) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .routes(item_routes())
        .route("/", get(scalar_ui))
        .split_for_parts();

    // Serve the OpenAPI JSON at /api-docs
    let spec = api.to_json().unwrap();
    router.route(
        "/api-docs/openapi.json",
        get(move || async move { ([("content-type", "application/json")], spec) }),
    )
}

#[event(fetch)]
async fn fetch(
    req: HttpRequest,
    _env: Env,
    _ctx: Context,
) -> Result<axum::http::Response<axum::body::Body>> {
    Ok(router().call(req).await?)
}
