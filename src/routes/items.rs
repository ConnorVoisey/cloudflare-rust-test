use axum::{http::StatusCode, Json};
use axum_valid::Valid;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use utoipa_axum::{router::UtoipaMethodRouter, routes};
use validator::Validate;

use crate::error::ApiError;

/// An item stored in the system.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
struct Item {
    /// Unique identifier.
    id: i32,
    /// Display name of the item.
    #[schema(example = "Widget")]
    name: String,
    /// Longer description (optional).
    #[schema(example = "A very fine widget indeed")]
    description: Option<String>,
    /// Quantity in stock.
    #[schema(example = 42, minimum = 0)]
    quantity: i32,
}

/// Request body for creating a new item.
#[derive(Debug, Deserialize, Validate, ToSchema)]
struct CreateItem {
    /// Display name – must be between 1 and 255 characters.
    #[validate(length(
        min = 1,
        max = 255,
        message = "name must be between 1 and 255 characters"
    ))]
    #[schema(example = "Widget", min_length = 1, max_length = 255)]
    name: String,

    /// Optional longer description – max 1000 characters.
    #[validate(length(max = 1000, message = "description must be at most 1000 characters"))]
    #[schema(example = "A very fine widget indeed", max_length = 1000)]
    description: Option<String>,

    /// Quantity in stock – must be non-negative.
    #[validate(range(min = 0, message = "quantity must be non-negative"))]
    #[schema(example = 42, minimum = 0)]
    quantity: i32,
}

#[utoipa::path(
    get,
    path = "/items",
    responses((status = OK, body = Vec<Item>)),
    tag = "items"
)]
async fn list_items() -> Json<Vec<Item>> {
    Json(vec![Item {
        id: 1,
        name: "Widget".into(),
        description: None,
        quantity: 5,
    }])
}

#[utoipa::path(
    post,
    path = "/items",
    tag = "items",
    request_body(
        content = CreateItem,
        description = "Item to create",
        content_type = "application/json"
    ),
    responses(
        (status = 201, description = "Item created successfully", body = Item),
        (status = 400, description = "Validation error"),
        (status = 500, description = "Internal server error", body = ApiError),
    )
)]
async fn create_item(
    Valid(Json(payload)): Valid<Json<CreateItem>>,
) -> Result<(StatusCode, Json<Item>), ApiError> {
    // TODO: replace with D1 insert
    let item = Item {
        id: 3,
        name: payload.name,
        description: payload.description,
        quantity: payload.quantity,
    };
    Ok((StatusCode::CREATED, Json(item)))
}

pub fn item_routes() -> UtoipaMethodRouter {
    routes!(list_items, create_item)
}
