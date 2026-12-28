use std::env;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Environment variable {0} tidak ditemukan")]
    MissingVariable(String),

    #[error("Nilai {0} tidak valid")]
    InvalidValue(String),
}

#[derive(Debug, Clone)]
pub struct Config {
    pub app_name: String,
    pub app_env: String,
    pub app_host: String,
    pub app_port: u16,
    pub database_url: String,
    pub jwt_secret: String,
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        let app_name = env::var("APP_NAME")
        .map_err(|_| ConfigError::MissingVariable("APP_NAME".to_string()))?;

        let app_env = env::var("APP_ENV")
        .map_err(|_| ConfigError::MissingVariable("APP_ENV".to_string()))?;

        let app_host = env::var("APP_HOST")
        .map_err(|_| ConfigError::MissingVariable("APP_HOST".to_string()))?;

        let app_port = env::var("APP_PORT")
        .map_err(|_| ConfigError::MissingVariable("APP_PORT".to_string()))?
        .parse::<u16>()
        .map_err(|_| ConfigError::InvalidValue("APP_PORT".to_string()))?;

        let database_url = env::var("DATABASE_URL")
        .map_err(|_| ConfigError::MissingVariable("DATABASE_URL".to_string()))?;

        let jwt_secret = env::var("JWT_SECRET")
        .map_err(|_| ConfigError::MissingVariable("JWT_SECRET".to_string()))?;

        Ok(Self {
            app_name,
            app_env,
            app_host,
            app_port,
            database_url,
            jwt_secret,
        })
    }
}