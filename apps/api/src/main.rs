use api::{config::Config, state::AppState};
use tracing_subscriber::{EnvFilter, fmt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // A local apps/api/.env is optional; real environment variables take precedence.
    let _ = dotenvy::dotenv();
    fmt()
        .json()
        .with_current_span(true)
        .with_span_list(false)
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,neo4rs=warn")),
        )
        .init();

    let config = Config::from_env()?;
    let state = AppState::new(&config)?;
    // Creates the Neo4j constraints and applies graph changes that didn't reach Neo4j at once.
    api::graph::spawn_worker(state.clone());
    let app = api::app(state, &config);

    let listener = tokio::net::TcpListener::bind(config.addr()).await?;
    tracing::info!(addr = %config.addr(), "api listening");
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
            tracing::info!("shutting down");
        })
        .await?;
    Ok(())
}
