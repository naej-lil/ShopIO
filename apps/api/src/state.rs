use std::path::{Path, PathBuf};

use sqlx::{PgPool, postgres::PgPoolOptions};

use crate::config::Config;

/// Secreto de desarrollo y tests. En producción `JWT_SECRET` es obligatorio.
pub const DEV_JWT_SECRET: &str = "shopio-dev-secret-no-usar-en-produccion";

/// Estado compartido inyectado en los controladores.
#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub cors_origin: String,
    /// Carpeta con la web compilada (`apps/web/dist`). En producción la API la sirve.
    pub static_dir: Option<PathBuf>,
    pub jwt_secret: String,
}

impl AppState {
    /// El pool es perezoso: no conecta hasta la primera consulta.
    ///
    /// # Errors
    /// Falla si `DATABASE_URL` no es una URL de Postgres válida.
    pub fn new(config: &Config) -> anyhow::Result<Self> {
        Ok(Self {
            db: PgPoolOptions::new()
                .max_connections(10)
                .connect_lazy(&config.database_url)?,
            cors_origin: config.cors_origin.clone(),
            static_dir: config.static_dir.clone(),
            jwt_secret: config.jwt_secret.clone(),
        })
    }

    /// Estado de tests sobre un pool ya creado (p. ej. el de `sqlx::test`).
    #[must_use]
    pub fn from_pool(db: PgPool) -> Self {
        Self {
            db,
            cors_origin: "http://localhost:4321".into(),
            static_dir: None,
            jwt_secret: DEV_JWT_SECRET.into(),
        }
    }

    /// Estado para tests que no tocan la base de datos.
    ///
    /// # Panics
    /// Nunca: la URL es constante y válida.
    #[must_use]
    pub fn for_tests() -> Self {
        Self::from_pool(
            PgPoolOptions::new()
                .connect_lazy("postgres://localhost/shopio_test")
                .expect("URL de test válida"),
        )
    }

    #[must_use]
    pub fn with_static_dir(mut self, dir: &Path) -> Self {
        self.static_dir = Some(dir.to_path_buf());
        self
    }
}
