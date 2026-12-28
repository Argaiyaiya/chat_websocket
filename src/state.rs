use sqlx::PgPool;

use crate::ws::hub::WSHub;
use crate::config::Config;

#[derive(Clone)]
pub struct AppState {

    pub db: PgPool,
    pub hub: WSHub,
    pub config: Config,
}

