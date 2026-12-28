use sqlx::PgPool;
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::models::{ServerMessage, Room, User};

pub async fn create_user(
    pool: &PgPool, 
    username: &str, 
    password_hash: &str,
) -> Result<User, sqlx::Error> {
    let user_id = Uuid::new_v4();
    
    sqlx::query_as::<_, User>(
        r#"
        INSERT INTO users (id, username, password_hash)
        VALUES ($1, $2, $3)
        RETURNING id, username, password_hash, created_at
        "#,
    )
    .bind(user_id)
    .bind(username)
    .bind(password_hash)
    .fetch_one(pool)
    .await
}

pub async fn find_user_by_username(
    pool: &PgPool,
    username: &str,
) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as::<_, User>(
        r#"
        SELECT id, username, password_hash, created_at
        FROM users
        WHERE username = $1
        "#,
    )
    .bind(username)
    .fetch_optional(pool)
    .await
}

pub async fn create_room(
    pool: &PgPool,
    name: &str,
    created_by: Uuid,
) -> Result<Room, sqlx::Error> {
    let room_id = Uuid::new_v4();

    sqlx::query_as::<_, Room>(
        r#"
        INSERT INTO rooms (id, name, created_by)
        VALUES ($1, $2, $3)
        RETURNING id, name, created_by, created_at
        "#,
    )
    .bind(room_id)
    .bind(name)
    .bind(created_by)
    .fetch_one(pool)
    .await
}

pub async fn get_all_rooms(pool: &PgPool) -> Result<Vec<Room>, sqlx::Error> {
    sqlx::query_as::<_, Room>(
        r#"
        SELECT id, name, created_by, created_at
        FROM rooms
        ORDER BY created_at DESC
        "#,
    )
    .fetch_all(pool)
    .await
}

pub async fn room_exists(pool: &PgPool, room_id: Uuid) -> Result<bool, sqlx::Error> {
    let exists = sqlx::query_scalar::<_, bool>(
        r#"
        SELECT EXISTS(SELECT 1 FROM rooms WHERE id = $1)
        "#,
    )
    .bind(room_id)
    .fetch_one(pool)
    .await?;

    Ok(exists)
}

pub async fn save_message(
    pool: &PgPool,
    room_id: Uuid,
    sender_id: Uuid,
    content: &str,
) -> Result<ServerMessage, sqlx::Error> {
    let message_id = Uuid::new_v4();

    let saved = sqlx::query_as::<_, ServerMessage>(
        r#"
            INSERT INTO message
            (id, room_id, sender_id, content)
            VALUES ($1, $2, $3, $4)
            RETURNING id, room_id, sender_id, content, created_at 
        "#,
    )
    .bind(message_id)
    .bind(room_id)
    .bind(sender_id)
    .bind(content)
    .fetch_one(pool)
    .await?;

    Ok(saved)
}

pub async fn get_messages_by_room(pool: &PgPool, room_id: Uuid, limit: i64, before: Option<DateTime<Utc>>
) -> Result<Vec<ServerMessage>, sqlx::Error> {
    let message = sqlx::query_as::<_, ServerMessage>(
        r#"
        SELECT id, room_id, sender_id, content, created_at
        FROM message
        WHERE room_id = $1
        AND ($3::timestamptz IS NULL OR created_at < $3)
        ORDER BY created_at DESC
        LIMIT $2
        "#,
    )
    .bind(room_id)
    .bind(limit)
    .bind(before)
    .fetch_all(pool)
    .await?;

    Ok(message)

}