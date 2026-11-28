//! Configuration from environment variables, with the M0 wave contract's defaults (plan #13).
//! Every variable is documented in `apps/api/.env.example`.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

/// Default port: Rust servers conventionally use 8080; the owner's local port rule
/// (1 + default + 4, AGENTS.md) makes it 18084.
pub const DEFAULT_PORT: u16 = 18084;
pub const DEFAULT_DATABASE_URL: &str = "postgres://postgres@127.0.0.1:15436/family_story";
pub const DEFAULT_NEO4J_URI: &str = "bolt://127.0.0.1:17691";
pub const DEFAULT_CORS_ORIGINS: &str =
    "http://127.0.0.1:15177,http://127.0.0.1:11424,tauri://localhost,http://tauri.localhost";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub host: IpAddr,
    pub port: u16,
    pub database_url: String,
    pub neo4j_uri: String,
    pub neo4j_user: String,
    pub neo4j_password: String,
    pub cors_origins: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ConfigError(pub String);

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ConfigError {}

impl Config {
    /// Reads the process environment.
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    /// Reads configuration through `lookup`, so tests don't touch the process environment.
    /// Empty values count as unset.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let get = |name: &str| {
            lookup(name)
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
        };

        let host = match get("API_HOST") {
            Some(v) => v
                .parse()
                .map_err(|_| ConfigError(format!("API_HOST is not an IP address: {v:?}")))?,
            None => IpAddr::V4(Ipv4Addr::LOCALHOST),
        };
        let port = match get("API_PORT") {
            Some(v) => v
                .parse()
                .map_err(|_| ConfigError(format!("API_PORT is not a port number: {v:?}")))?,
            None => DEFAULT_PORT,
        };
        let cors_origins = get("API_CORS_ORIGINS")
            .unwrap_or_else(|| DEFAULT_CORS_ORIGINS.to_string())
            .split(',')
            .map(|o| o.trim().trim_end_matches('/').to_string())
            .filter(|o| !o.is_empty())
            .collect();

        Ok(Self {
            host,
            port,
            database_url: get("DATABASE_URL").unwrap_or_else(|| DEFAULT_DATABASE_URL.to_string()),
            neo4j_uri: get("NEO4J_URI").unwrap_or_else(|| DEFAULT_NEO4J_URI.to_string()),
            // Local Neo4j runs with NEO4J_AUTH=none, which accepts any credentials.
            neo4j_user: get("NEO4J_USER").unwrap_or_else(|| "neo4j".to_string()),
            neo4j_password: get("NEO4J_PASSWORD").unwrap_or_default(),
            cors_origins,
        })
    }

    pub fn addr(&self) -> SocketAddr {
        SocketAddr::new(self.host, self.port)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn cfg(vars: &[(&str, &str)]) -> Result<Config, ConfigError> {
        let map: HashMap<String, String> = vars
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        Config::from_lookup(|k| map.get(k).cloned())
    }

    #[test]
    fn defaults_follow_the_wave_contract() {
        let c = cfg(&[]).unwrap();
        assert_eq!(c.addr().to_string(), "127.0.0.1:18084");
        assert_eq!(c.database_url, DEFAULT_DATABASE_URL);
        assert_eq!(c.neo4j_uri, DEFAULT_NEO4J_URI);
        assert_eq!(
            c.cors_origins,
            [
                "http://127.0.0.1:15177",
                "http://127.0.0.1:11424",
                "tauri://localhost",
                "http://tauri.localhost"
            ]
        );
    }

    #[test]
    fn reads_overrides_and_trims_origins() {
        let c = cfg(&[
            ("API_PORT", "9000"),
            ("API_HOST", "0.0.0.0"),
            ("API_CORS_ORIGINS", " http://a.test/ , ,http://b.test "),
        ])
        .unwrap();
        assert_eq!(c.addr().to_string(), "0.0.0.0:9000");
        assert_eq!(c.cors_origins, ["http://a.test", "http://b.test"]);
    }

    #[test]
    fn empty_values_count_as_unset() {
        let c = cfg(&[("API_PORT", ""), ("DATABASE_URL", "  ")]).unwrap();
        assert_eq!(c.port, DEFAULT_PORT);
        assert_eq!(c.database_url, DEFAULT_DATABASE_URL);
    }

    #[test]
    fn rejects_bad_port_and_host() {
        assert!(
            cfg(&[("API_PORT", "abc")])
                .unwrap_err()
                .0
                .contains("API_PORT")
        );
        assert!(cfg(&[("API_PORT", "70000")]).is_err());
        assert!(
            cfg(&[("API_HOST", "localhost")])
                .unwrap_err()
                .0
                .contains("API_HOST")
        );
    }
}
