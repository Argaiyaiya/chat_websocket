mod routes;
mod state;
mod handlers;
mod config;
mod ws;
mod models;
mod repository;
mod error;
mod auth;
mod docs;


use tokio::net::TcpListener;
use std::time::Duration;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

use crate::config::Config;
use crate::state::AppState;
use crate::ws::hub::WSHub;

async fn create_pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .min_connections(5)
        .acquire_timeout(Duration::from_secs(5))
        .connect(database_url)
        .await?;

    Ok(pool)
}


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Membaca file .env
    dotenvy::dotenv().ok();

    // mengaktifkan sistem logging tracing
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "chat_ws=debug,tower_http=debug".into()),
    ).init();

    // Membaca konfigurasi
    let config = Config::from_env()?;

    let address = format!(
        "{}:{}",
        config.app_host,
        config.app_port        
    );

    // Connect database
    let db = create_pool(&config.database_url).await?;
    println!("Database connected");

    // Menjalankan migration
    sqlx::migrate!("./migrations")
        .run(&db)
        .await?;

    println!("Database migration completed");

    // Create AppState
    let state = AppState {
        config,
        db,
        hub: WSHub::new(),
    };

    //Create router
    let app = routes::create_router(state);

    // Create TCP Listener
    let listener = TcpListener::bind(&address).await?;

    println!("Server running at {}", address);

    // Server
    axum::serve(listener, app).await?;

    Ok(())
}

