use api::{app, config::Config, state::AppState};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let config = Config::from_env()?;
    let state = AppState::new(&config)?;
    sqlx::migrate!("./migrations").run(&state.db).await?;
    let listener = tokio::net::TcpListener::bind(config.addr()).await?;

    tracing::info!("API escuchando en http://{}", listener.local_addr()?);
    axum::serve(listener, app(state)).await?;
    Ok(())
}
