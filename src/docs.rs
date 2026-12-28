use utoipa::{
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
    Modify, OpenApi,
};

use crate::handlers;
use crate::models::{
    AuthResponse, ClientMessage, CreatedRoomRequest, ErrorResponse, LoginRequest, RegisterRequest,
    Room, ServerMessage,
};

pub struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .build(),
                ),
            );
        }
    }
}

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Chat WebSocket API",
        version = "0.1.0",
        description = "Backend REST API & WebSocket Chat Server.\n\n### WebSocket Endpoint\n- URL: `ws://127.0.0.1:3000/ws/{room_id}?token=<JWT_TOKEN>`\n- Kirim JSON sesuai schema `ClientMessage` dan terima broadcast `ServerMessage`."
    ),
    paths(
        handlers::health,
        handlers::app_info,
        handlers::register,
        handlers::login,
        handlers::create_room,
        handlers::get_rooms,
        handlers::get_room_messages,
    ),
    components(
        schemas(
            ClientMessage,
            ServerMessage,
            RegisterRequest,
            LoginRequest,
            AuthResponse,
            Room,
            CreatedRoomRequest,
            ErrorResponse,
        )
    ),
    modifiers(&SecurityAddon),
    tags(
        (name = "System", description = "Health & info server"),
        (name = "Auth", description = "Registrasi & login JWT"),
        (name = "Rooms", description = "Manajemen room chat"),
        (name = "Messages", description = "Riwayat pesan chat"),
    )
)]
pub struct ApiDoc;
