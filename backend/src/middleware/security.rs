use crate::AppState;
use axum::{
    body::Body,
    extract::ConnectInfo,
    extract::State,
    http::{header, Request, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use std::{collections::HashMap, net::SocketAddr, sync::Mutex, time::Instant};

pub async fn policy(State(state): State<AppState>, request: Request<Body>, next: Next) -> Response {
    let started = Instant::now();
    let path = request.uri().path().to_owned();
    let method = request.method().clone();
    if !path.starts_with("/api/v1/health") && !state.rate_limit.allow(client_key(&request)) {
        let mut response = (StatusCode::TOO_MANY_REQUESTS, axum::Json(serde_json::json!({"success":false,"message":"Batas permintaan tercapai","error":{"code":"RATE_LIMITED"}}))).into_response();
        add_headers(response.headers_mut());
        tracing::warn!(%method, %path, elapsed_ms=started.elapsed().as_millis(), "request rate limited");
        return response;
    }
    let request_id = request
        .extensions()
        .get::<String>()
        .cloned()
        .unwrap_or_default();
    let mut response = next.run(request).await;
    add_headers(response.headers_mut());
    tracing::info!(%method, %path, status=response.status().as_u16(), elapsed_ms=started.elapsed().as_millis(), request_id=%request_id, "http request completed");
    response
}

fn client_key(request: &Request<Body>) -> String {
    request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ConnectInfo(address)| address.ip().to_string())
        .unwrap_or_else(|| "local-test-client".to_owned())
}

fn add_headers(headers: &mut axum::http::HeaderMap) {
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        "nosniff".parse().expect("static header"),
    );
    headers.insert(
        header::X_FRAME_OPTIONS,
        "DENY".parse().expect("static header"),
    );
    headers.insert(
        header::REFERRER_POLICY,
        "no-referrer".parse().expect("static header"),
    );
    headers.insert(
        header::HeaderName::from_static("permissions-policy"),
        "camera=(), microphone=(), geolocation=()"
            .parse()
            .expect("static header"),
    );
    headers.insert(
        header::HeaderName::from_static("cache-control"),
        "no-store".parse().expect("static header"),
    );
}

#[derive(Debug)]
pub struct RateLimiter {
    entries: Mutex<HashMap<String, (Instant, u32)>>,
    max: u32,
    window: std::time::Duration,
}
impl RateLimiter {
    pub fn new(max: u32, window: std::time::Duration) -> Self {
        Self {
            entries: Mutex::new(HashMap::new()),
            max,
            window,
        }
    }
    pub fn allow(&self, key: String) -> bool {
        let now = Instant::now();
        let Ok(mut entries) = self.entries.lock() else {
            return false;
        };
        if entries.len() > 10_000 {
            entries.retain(|_, (started, _)| now.duration_since(*started) < self.window);
        }
        let entry = entries.entry(key).or_insert((now, 0));
        if now.duration_since(entry.0) >= self.window {
            *entry = (now, 0);
        }
        if entry.1 >= self.max {
            return false;
        }
        entry.1 += 1;
        true
    }
}
