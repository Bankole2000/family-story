//! Shared state: the PostgreSQL pool and the Neo4j connection. Both connect lazily, so the
//! api starts and keeps serving while a database is down; `/health` reports it.

use std::sync::Arc;

use neo4rs::{ConfigBuilder, Graph};
use sqlx::{PgPool, postgres::PgPoolOptions};
use tokio::sync::Mutex;

use crate::{config::Config, google::GoogleKeys, health::CHECK_TIMEOUT};

#[derive(Clone)]
pub struct AppState {
    pub pg: PgPool,
    pub neo4j: Neo4j,
    /// The settings handlers read (password policy, session lifetime, `/v1/meta` values).
    pub config: Arc<Config>,
    /// Google's ID-token signing keys, cached (TASK-013).
    pub google: Arc<GoogleKeys>,
}

impl AppState {
    pub fn new(config: &Config) -> Result<Self, sqlx::Error> {
        let pg = PgPoolOptions::new()
            .max_connections(10)
            .acquire_timeout(CHECK_TIMEOUT)
            .connect_lazy(&config.database_url)?;
        Ok(Self {
            pg,
            neo4j: Neo4j::new(config),
            config: Arc::new(config.clone()),
            google: Arc::new(GoogleKeys::new(
                config.google_jwks_url.clone(),
                std::time::Duration::from_millis(config.google_jwks_timeout_ms),
            )),
        })
    }
}

/// A Neo4j connection made on first use and made again after it fails.
#[derive(Clone)]
pub struct Neo4j {
    uri: String,
    user: String,
    password: String,
    graph: Arc<Mutex<Option<Graph>>>,
}

impl Neo4j {
    pub fn new(config: &Config) -> Self {
        Self {
            uri: config.neo4j_uri.clone(),
            user: config.neo4j_user.clone(),
            password: config.neo4j_password.clone(),
            graph: Arc::new(Mutex::new(None)),
        }
    }

    /// The graph, connecting first if needed.
    pub async fn graph(&self) -> Result<Graph, neo4rs::Error> {
        let mut slot = self.graph.lock().await;
        if let Some(g) = slot.as_ref() {
            return Ok(g.clone());
        }
        let config = ConfigBuilder::default()
            .uri(self.uri.as_str())
            .user(self.user.as_str())
            .password(self.password.as_str())
            .max_connections(10)
            .build()?;
        let g = Graph::connect(config).await?;
        *slot = Some(g.clone());
        Ok(g)
    }

    /// Forgets the connection, so the next use connects again.
    pub async fn reset(&self) {
        *self.graph.lock().await = None;
    }

    /// Runs `RETURN 1`; on failure the connection is dropped and made again next time.
    pub async fn ping(&self) -> Result<(), neo4rs::Error> {
        let result = async {
            let g = self.graph().await?;
            g.run(neo4rs::query("RETURN 1")).await
        }
        .await;
        if result.is_err() {
            self.reset().await;
        }
        result
    }
}
