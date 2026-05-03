use anyhow::Result;
use dotenvy::dotenv;
use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub bind_addr: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        if let Err(e) = dotenv() {
            // File not found (no .env) is normal in production; warn on parse errors
            if !matches!(e, dotenvy::Error::Io(_)) {
                tracing::warn!(".env load error: {e}");
            }
        }
        Ok(Self {
            database_url: env::var("DATABASE_URL").expect("DATABASE_URL must be set"),
            bind_addr: env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".to_string()),
        })
    }
}
