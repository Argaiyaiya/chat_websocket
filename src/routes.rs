use axum::http::{header, HeaderValue, Method};
use axum::{
    routing::{get, post},
    Router,
};
use tower_http::{
    cors::{AllowOrigin, CorsLayer},
    trace::TraceLayer,
};
use utoipa::OpenApi;
use utoipa_scalar::{Scalar, Servable};

use crate::docs::ApiDoc;
use crate::handlers::{
    app_info, create_room, get_room_messages, get_rooms, health, login, register,
};
use crate::state::AppState;
use crate::ws::handler::ws_handler;

pub fn create_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list([
            HeaderValue::from_static("http://127.0.0.1:3000"),
            HeaderValue::from_static("http://localhost:3000"),
        ]))
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE]);

    Router::new()
        .route("/health", get(health))
        .route("/app-info", get(app_info))
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/rooms", post(create_room).get(get_rooms))
        .route("/ws/{room_id}", get(ws_handler))
        .route("/rooms/{room_id}/messages", get(get_room_messages))
        .merge(Scalar::with_url("/docs", ApiDoc::openapi()))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}