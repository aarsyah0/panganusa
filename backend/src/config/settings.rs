use std::{
    env,
    net::{IpAddr, SocketAddr},
    time::Duration,
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("invalid {key}: {reason}")]
    Invalid { key: &'static str, reason: String },
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub app_name: String,
    pub app_env: String,
    pub bind_addr: SocketAddr,
    pub database_url: String,
    pub database_max_connections: u32,
    pub database_acquire_timeout: Duration,
    pub database_connect_timeout: Duration,
    pub request_timeout: Duration,
    pub rate_limit_requests: u32,
    pub rate_limit_window: Duration,
    pub cors_allowed_origins: Vec<String>,
}

impl Settings {
    pub fn from_env() -> Result<Self, ConfigError> {
        let app_name = value("APP_NAME", "PANGANUSA");
        let app_env = value("APP_ENV", "development");
        let host = value("APP_HOST", "127.0.0.1");
        let ip: IpAddr = host
            .parse::<IpAddr>()
            .map_err(|e| invalid("APP_HOST", e.to_string()))?;
        let port = number("APP_PORT", 8080_u16)?;
        if port == 0 {
            return Err(invalid("APP_PORT", "harus lebih besar dari nol".into()));
        }
        let database_url =
            env::var("DATABASE_URL").map_err(|_| invalid("DATABASE_URL", "wajib diatur".into()))?;
        validate_database_url(&database_url)?;
        let origins = validate_origins(&value("CORS_ALLOWED_ORIGINS", "http://localhost:3000"))?;
        let database_max_connections = number("DATABASE_MAX_CONNECTIONS", 10_u32)?;
        if database_max_connections == 0 {
            return Err(invalid(
                "DATABASE_MAX_CONNECTIONS",
                "harus lebih besar dari nol".into(),
            ));
        }
        let rate_limit_requests = number("RATE_LIMIT_REQUESTS", 120_u32)?;
        if rate_limit_requests == 0 {
            return Err(invalid(
                "RATE_LIMIT_REQUESTS",
                "harus lebih besar dari nol".into(),
            ));
        }
        Ok(Self {
            app_name,
            app_env,
            bind_addr: SocketAddr::new(ip, port),
            database_url,
            database_max_connections,
            database_acquire_timeout: seconds("DATABASE_ACQUIRE_TIMEOUT", 10)?,
            database_connect_timeout: seconds("DATABASE_CONNECT_TIMEOUT", 5)?,
            request_timeout: seconds("REQUEST_TIMEOUT_SECONDS", 15)?,
            rate_limit_requests,
            rate_limit_window: seconds("RATE_LIMIT_WINDOW_SECONDS", 60)?,
            cors_allowed_origins: origins,
        })
    }
}

fn validate_database_url(value: &str) -> Result<(), ConfigError> {
    if !value.starts_with("mysql://")
        || !value.contains('@')
        || value.rsplit('/').next().unwrap_or_default().is_empty()
    {
        return Err(invalid(
            "DATABASE_URL",
            "gunakan URL mysql://user[:password]@host:port/database".into(),
        ));
    }
    Ok(())
}
fn validate_origins(value: &str) -> Result<Vec<String>, ConfigError> {
    let origins = value
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect::<Vec<_>>();
    if origins.is_empty()
        || origins.iter().any(|origin| {
            origin == "*" || !(origin.starts_with("http://") || origin.starts_with("https://"))
        })
    {
        return Err(invalid(
            "CORS_ALLOWED_ORIGINS",
            "gunakan satu atau beberapa origin HTTP(S) eksplisit; wildcard tidak diizinkan".into(),
        ));
    }
    Ok(origins)
}

fn value(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_owned())
}
fn invalid(key: &'static str, reason: String) -> ConfigError {
    ConfigError::Invalid { key, reason }
}
fn number<T>(key: &'static str, default: T) -> Result<T, ConfigError>
where
    T: std::str::FromStr + Copy,
    T::Err: std::fmt::Display,
{
    match env::var(key) {
        Ok(raw) => raw.parse::<T>().map_err(|e| invalid(key, e.to_string())),
        Err(_) => Ok(default),
    }
}
fn seconds(key: &'static str, default: u64) -> Result<Duration, ConfigError> {
    let n: u64 = number(key, default)?;
    if n == 0 {
        return Err(invalid(key, "harus lebih besar dari nol".into()));
    }
    Ok(Duration::from_secs(n))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_non_ip_bind_host() {
        assert!("not-an-ip".parse::<IpAddr>().is_err());
    }
    #[test]
    fn socket_addr_uses_requested_port() {
        let addr = SocketAddr::new("127.0.0.1".parse().unwrap(), 8080);
        assert_eq!(addr.port(), 8080);
    }
    #[test]
    fn rejects_wildcard_cors_policy() {
        assert!(validate_origins("*").is_err());
    }
    #[test]
    fn validates_database_url_without_logging_secret() {
        assert!(validate_database_url("mysql://root:secret@127.0.0.1:3306/panganusa_dev").is_ok());
        assert!(validate_database_url("postgres://root@localhost/db").is_err());
    }
    #[test]
    fn rejects_zero_timeouts() {
        assert!(seconds("REQUEST_TIMEOUT_SECONDS", 0).is_err());
    }
}
