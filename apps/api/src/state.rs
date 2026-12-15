use sqlx::PgPool;

use crate::config::AppConfig;
use crate::services::rate_limit::RateLimiter;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub config: AppConfig,
    pub http: reqwest::Client,
    pub limiter: RateLimiter,
}

impl AppState {
    pub fn new(db: PgPool, config: AppConfig) -> Self {
        let http = reqwest::Client::builder()
            .build()
            .expect("failed to build reqwest client");
        Self {
            db,
            config,
            http,
            limiter: RateLimiter::new(),
        }
    }
}
