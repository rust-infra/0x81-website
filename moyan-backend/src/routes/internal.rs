use axum::{Router, middleware, routing::post};

use crate::{
    controllers::internal,
    middleware::error::AppState,
    middleware::internal_auth::internal_token_middleware,
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/users/ensure", post(internal::ensure_user))
        .layer(middleware::from_fn(internal_token_middleware))
}
