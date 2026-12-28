use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

use crate::{
    auth::{create_jwt, hash_password, verify_password, AuthUser},
    error::AppError,
    models::{
        AuthResponse, CreatedRoomRequest, ErrorResponse, LoginRequest, PaginationQuery,
        RegisterRequest, Room, ServerMessage,
    },
    repository,
    state::AppState,
};

#[utoipa::path(
    get,
    path = "/health",
    tag = "System",
    responses(
        (status = 200, description = "Server aktif", body = String)
    )
)]
pub async fn health() -> &'static str {
    "Chat WebSocket Server is Running"
}

#[utoipa::path(
    get,
    path = "/app-info",
    tag = "System",
    responses(
        (status = 200, description = "Informasi aplikasi", body = String)
    )
)]
pub async fn app_info(State(state): State<AppState>) -> String {
    format!(
        "Application: {}\nEnvironment: {}",
        state.config.app_name, state.config.app_env
    )
}

#[utoipa::path(
    post,
    path = "/register",
    tag = "Auth",
    request_body = RegisterRequest,
    responses(
        (status = 201, description = "Registrasi berhasil", body = AuthResponse),
        (status = 400, description = "Input tidak valid atau username sudah dipakai", body = ErrorResponse)
    )
)]
pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<AuthResponse>), AppError> {
    let username = payload.username.trim();
    if username.is_empty() || payload.password.len() < 6 {
        return Err(AppError::BadRequest(
            "Invalid username or password must be 6 characters".to_string(),
        ));
    }

    if repository::find_user_by_username(&state.db, username)
        .await?
        .is_some()
    {
        return Err(AppError::BadRequest("Username already taken".to_string()));
    }

    let password = payload.password.clone();
    let hashed_password = tokio::task::spawn_blocking(move || hash_password(&password))
        .await
        .map_err(|_| AppError::BadRequest("Gagal memproses password".to_string()))??;

    let user = repository::create_user(&state.db, username, &hashed_password).await?;
    let token = create_jwt(user.id, &user.username, &state.config.jwt_secret)?;

    Ok((
        StatusCode::CREATED,
        Json(AuthResponse {
            token,
            user_id: user.id,
            username: user.username,
        }),
    ))
}

#[utoipa::path(
    post,
    path = "/login",
    tag = "Auth",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login berhasil", body = AuthResponse),
        (status = 401, description = "Username atau password salah", body = ErrorResponse)
    )
)]
pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    let user = repository::find_user_by_username(&state.db, payload.username.trim())
        .await?
        .ok_or_else(|| AppError::Unauthorized("Username or Password Salah".to_string()))?;

    let password = payload.password.clone();
    let password_hash = user.password_hash.clone();
    let is_valid =
        tokio::task::spawn_blocking(move || verify_password(&password, &password_hash))
            .await
            .map_err(|_| AppError::Unauthorized("Username or Password Salah".to_string()))??;

    if !is_valid {
        return Err(AppError::Unauthorized(
            "Username or Password Salah".to_string(),
        ));
    }

    let token = create_jwt(user.id, &user.username, &state.config.jwt_secret)?;

    Ok(Json(AuthResponse {
        token,
        user_id: user.id,
        username: user.username,
    }))
}

#[utoipa::path(
    post,
    path = "/rooms",
    tag = "Rooms",
    security(("bearer_auth" = [])),
    request_body = CreatedRoomRequest,
    responses(
        (status = 201, description = "Room berhasil dibuat", body = Room),
        (status = 400, description = "Nama room tidak valid", body = ErrorResponse),
        (status = 401, description = "Token tidak valid", body = ErrorResponse)
    )
)]
pub async fn create_room(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreatedRoomRequest>,
) -> Result<(StatusCode, Json<Room>), AppError> {
    let name = payload.name.trim();
    if name.is_empty() {
        return Err(AppError::BadRequest(
            "Nama room tidak boleh Kosong".to_string(),
        ));
    }

    let room = repository::create_room(&state.db, name, auth.user_id).await?;
    Ok((StatusCode::CREATED, Json(room)))
}

#[utoipa::path(
    get,
    path = "/rooms",
    tag = "Rooms",
    security(("bearer_auth" = [])),
    responses(
        (status = 200, description = "Daftar seluruh room", body = [Room]),
        (status = 401, description = "Token tidak valid", body = ErrorResponse)
    )
)]
pub async fn get_rooms(
    _auth: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<Room>>, AppError> {
    let rooms = repository::get_all_rooms(&state.db).await?;

    Ok(Json(rooms))
}

#[utoipa::path(
    get,
    path = "/rooms/{room_id}/messages",
    tag = "Messages",
    security(("bearer_auth" = [])),
    params(
        ("room_id" = Uuid, Path, description = "UUID room"),
        PaginationQuery
    ),
    responses(
        (status = 200, description = "Daftar riwayat pesan", body = [ServerMessage]),
        (status = 400, description = "Format UUID tidak valid", body = ErrorResponse),
        (status = 401, description = "Token tidak valid", body = ErrorResponse),
        (status = 404, description = "Room tidak di temukan", body = ErrorResponse)
    )
)]
pub async fn get_room_messages(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(room_id): Path<Uuid>,
    Query(params): Query<PaginationQuery>,
) -> Result<Json<Vec<ServerMessage>>, AppError> {
    if !repository::room_exists(&state.db, room_id).await?{
        return Err(AppError::NotFound("Room tidak ditemukan".to_string()));
    }
    
    let limit = params.limit.unwrap_or(50).clamp(1, 100);
    let messages =
        repository::get_messages_by_room(&state.db, room_id, limit, params.before).await?;

    Ok(Json(messages))
}