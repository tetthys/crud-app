// src/server/state.rs
use std::sync::Arc;

#[cfg(feature = "ssr")]
use sqlx::MySqlPool;

#[derive(Clone)]
pub struct AppState {
    // English comment: shared DB pool (clone is cheap; internally Arc)
    #[cfg(feature = "ssr")]
    pub db: MySqlPool,
}

impl AppState {
    #[cfg(feature = "ssr")]
    pub async fn new_from_env() -> Result<Self, sqlx::Error> {
        // English comment: sqlx reads DATABASE_URL from env by default via connect.
        let db = MySqlPool::connect(&std::env::var("DATABASE_URL").expect("DATABASE_URL missing"))
            .await?;
        Ok(Self { db })
    }

    #[cfg(feature = "ssr")]
    pub fn db(&self) -> &MySqlPool {
        &self.db
    }
}
