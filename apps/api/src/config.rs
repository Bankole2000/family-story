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
/// J-01 wave contract (plan #60), Settings.
pub const DEFAULT_PASSWORD_MIN_LENGTH: usize = 10;
pub const DEFAULT_SESSION_TTL_DAYS: u32 = 30;
pub const DEFAULT_MIN_APP_VERSION: &str = "0.0.0";
pub const DEFAULT_OUTBOX_RETRY_SECONDS: u64 = 5;
/// Google's signing keys for ID tokens.
pub const DEFAULT_GOOGLE_JWKS_URL: &str = "https://www.googleapis.com/oauth2/v3/certs";
pub const DEFAULT_GOOGLE_JWKS_TIMEOUT_MS: u64 = 3000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub host: IpAddr,
    pub port: u16,
    pub database_url: String,
    pub neo4j_uri: String,
    pub neo4j_user: String,
    pub neo4j_password: String,
    pub cors_origins: Vec<String>,
    /// Shortest password accepted at sign-up, in characters.
    pub password_min_length: usize,
    /// Days a session lasts since it was last used (sliding expiry).
    pub session_ttl_days: u32,
    /// Whether the `fs_session` cookie carries `Secure`. Off locally (plain http).
    pub cookie_secure: bool,
    /// Oldest app version the api supports, reported by `/v1/meta`.
    pub min_app_version: String,
    /// Google OAuth client IDs reported by `/v1/meta`; `None` until configured.
    pub google_client_id_web: Option<String>,
    pub google_client_id_android: Option<String>,
    /// Seconds between the worker's passes over pending graph changes; failed changes back off
    /// from this, doubling up to 64 times it.
    pub outbox_retry_seconds: u64,
    /// Whether a Google sign-in whose email matches a password account signs in to it and links
    /// the Google account (owner, 2026-12-11). When false it answers 409 `account_exists`.
    pub google_link_by_email: bool,
    /// Where Google's signing keys are fetched from; tests point it at a local server.
    pub google_jwks_url: String,
    /// How long fetching Google's keys may take, in milliseconds.
    pub google_jwks_timeout_ms: u64,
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

        let password_min_length = match get("PASSWORD_MIN_LENGTH") {
            Some(v) => v
                .parse::<usize>()
                .ok()
                .filter(|n| (1..=MAX_PASSWORD_LENGTH).contains(n))
                .ok_or_else(|| {
                    ConfigError(format!(
                        "PASSWORD_MIN_LENGTH is not a number from 1 to {MAX_PASSWORD_LENGTH}: {v:?}"
                    ))
                })?,
            None => DEFAULT_PASSWORD_MIN_LENGTH,
        };
        let session_ttl_days = match get("SESSION_TTL_DAYS") {
            Some(v) => v
                .parse::<u32>()
                .ok()
                .filter(|n| (1..=3650).contains(n))
                .ok_or_else(|| {
                    ConfigError(format!(
                        "SESSION_TTL_DAYS is not a number of days from 1 to 3650: {v:?}"
                    ))
                })?,
            None => DEFAULT_SESSION_TTL_DAYS,
        };
        let cookie_secure = match get("API_COOKIE_SECURE").map(|v| v.to_ascii_lowercase()) {
            None => false,
            Some(v) if v == "true" || v == "1" => true,
            Some(v) if v == "false" || v == "0" => false,
            Some(v) => {
                return Err(ConfigError(format!(
                    "API_COOKIE_SECURE is not true or false: {v:?}"
                )));
            }
        };
        let google_link_by_email = match get("GOOGLE_LINK_BY_EMAIL").map(|v| v.to_ascii_lowercase())
        {
            None => true,
            Some(v) if v == "true" || v == "1" => true,
            Some(v) if v == "false" || v == "0" => false,
            Some(v) => {
                return Err(ConfigError(format!(
                    "GOOGLE_LINK_BY_EMAIL is not true or false: {v:?}"
                )));
            }
        };
        let google_jwks_timeout_ms = match get("GOOGLE_JWKS_TIMEOUT_MS") {
            Some(v) => v
                .parse::<u64>()
                .ok()
                .filter(|n| (100..=60_000).contains(n))
                .ok_or_else(|| {
                    ConfigError(format!(
                        "GOOGLE_JWKS_TIMEOUT_MS is not a number of milliseconds from 100 to 60000: {v:?}"
                    ))
                })?,
            None => DEFAULT_GOOGLE_JWKS_TIMEOUT_MS,
        };
        let min_app_version =
            get("MIN_APP_VERSION").unwrap_or_else(|| DEFAULT_MIN_APP_VERSION.to_string());
        if !is_version(&min_app_version) {
            return Err(ConfigError(format!(
                "MIN_APP_VERSION is not a version like 1.2.3: {min_app_version:?}"
            )));
        }

        let outbox_retry_seconds = match get("OUTBOX_RETRY_SECONDS") {
            Some(v) => v
                .parse::<u64>()
                .ok()
                .filter(|n| (1..=3600).contains(n))
                .ok_or_else(|| {
                    ConfigError(format!(
                        "OUTBOX_RETRY_SECONDS is not a number of seconds from 1 to 3600: {v:?}"
                    ))
                })?,
            None => DEFAULT_OUTBOX_RETRY_SECONDS,
        };

        Ok(Self {
            host,
            port,
            database_url: get("DATABASE_URL").unwrap_or_else(|| DEFAULT_DATABASE_URL.to_string()),
            neo4j_uri: get("NEO4J_URI").unwrap_or_else(|| DEFAULT_NEO4J_URI.to_string()),
            // Local Neo4j runs with NEO4J_AUTH=none, which accepts any credentials.
            neo4j_user: get("NEO4J_USER").unwrap_or_else(|| "neo4j".to_string()),
            neo4j_password: get("NEO4J_PASSWORD").unwrap_or_default(),
            cors_origins,
            password_min_length,
            session_ttl_days,
            cookie_secure,
            min_app_version,
            google_client_id_web: get("GOOGLE_CLIENT_ID_WEB"),
            google_client_id_android: get("GOOGLE_CLIENT_ID_ANDROID"),
            outbox_retry_seconds,
            google_link_by_email,
            google_jwks_url: get("GOOGLE_JWKS_URL")
                .unwrap_or_else(|| DEFAULT_GOOGLE_JWKS_URL.to_string()),
            google_jwks_timeout_ms,
        })
    }

    pub fn addr(&self) -> SocketAddr {
        SocketAddr::new(self.host, self.port)
    }
}

/// Longest password accepted, in characters: bounds the hashing work one request can ask for.
pub const MAX_PASSWORD_LENGTH: usize = 1024;

/// `MAJOR.MINOR.PATCH`, each a number.
fn is_version(v: &str) -> bool {
    let parts: Vec<&str> = v.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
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
    fn auth_and_meta_defaults_follow_the_j01_contract() {
        let c = cfg(&[]).unwrap();
        assert_eq!(c.password_min_length, 10);
        assert_eq!(c.session_ttl_days, 30);
        assert!(!c.cookie_secure, "local default is a non-Secure cookie");
        assert_eq!(c.min_app_version, "0.0.0");
        assert_eq!(c.google_client_id_web, None);
        assert_eq!(c.google_client_id_android, None);
        assert_eq!(c.outbox_retry_seconds, 5);
        assert!(c.google_link_by_email);
        assert_eq!(
            c.google_jwks_url,
            "https://www.googleapis.com/oauth2/v3/certs"
        );
        assert_eq!(c.google_jwks_timeout_ms, 3000);
    }

    #[test]
    fn reads_auth_and_meta_overrides() {
        let c = cfg(&[
            ("PASSWORD_MIN_LENGTH", "12"),
            ("SESSION_TTL_DAYS", "7"),
            ("API_COOKIE_SECURE", "TRUE"),
            ("MIN_APP_VERSION", "1.4.0"),
            ("GOOGLE_CLIENT_ID_WEB", "web-id"),
            ("GOOGLE_CLIENT_ID_ANDROID", " android-id "),
        ])
        .unwrap();
        assert_eq!(c.password_min_length, 12);
        assert_eq!(c.session_ttl_days, 7);
        assert!(c.cookie_secure);
        assert_eq!(c.min_app_version, "1.4.0");
        assert_eq!(c.google_client_id_web.as_deref(), Some("web-id"));
        assert_eq!(c.google_client_id_android.as_deref(), Some("android-id"));
    }

    #[test]
    fn rejects_bad_auth_and_meta_values() {
        for (name, value) in [
            ("PASSWORD_MIN_LENGTH", "0"),
            ("PASSWORD_MIN_LENGTH", "ten"),
            ("SESSION_TTL_DAYS", "0"),
            ("SESSION_TTL_DAYS", "-1"),
            ("API_COOKIE_SECURE", "yes please"),
            ("MIN_APP_VERSION", "1.2"),
            ("MIN_APP_VERSION", "v1.2.3"),
            ("OUTBOX_RETRY_SECONDS", "0"),
            ("OUTBOX_RETRY_SECONDS", "soon"),
            ("GOOGLE_LINK_BY_EMAIL", "maybe"),
            ("GOOGLE_JWKS_TIMEOUT_MS", "0"),
            ("GOOGLE_JWKS_TIMEOUT_MS", "fast"),
        ] {
            let err = cfg(&[(name, value)]).unwrap_err();
            assert!(err.0.contains(name), "{name}={value}: {err}");
        }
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
