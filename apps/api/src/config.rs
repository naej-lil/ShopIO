use anyhow::Context;

/// Configuración leída de variables de entorno (ver `.env.example`).
#[derive(Debug, Clone)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub cors_origin: String,
    pub static_dir: Option<std::path::PathBuf>,
}

impl Config {
    /// # Errors
    /// Falla si falta `DATABASE_URL` o `API_PORT` no es un número válido.
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Self {
            host: std::env::var("API_HOST").unwrap_or_else(|_| "127.0.0.1".into()),
            port: std::env::var("API_PORT")
                .unwrap_or_else(|_| "8080".into())
                .parse()
                .context("API_PORT debe ser un número")?,
            database_url: std::env::var("DATABASE_URL").context("falta DATABASE_URL")?,
            cors_origin: std::env::var("CORS_ORIGIN")
                .unwrap_or_else(|_| "http://localhost:4321".into()),
            static_dir: std::env::var("STATIC_DIR").ok().map(Into::into),
        })
    }

    #[must_use]
    pub fn addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}
