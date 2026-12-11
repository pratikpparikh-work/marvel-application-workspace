use std::collections::HashMap;
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant};

use laravel::http::{Next, Request, Response};

struct ClientState {
    count: u64,
    window_start: Instant,
}

#[derive(Clone)]
pub struct RateLimitMiddleware {
    requests_per_minute: u64,
    burst: u64,
    clients: Arc<std::sync::Mutex<HashMap<String, ClientState>>>,
}

impl RateLimitMiddleware {
    pub fn new(requests_per_minute: u64, burst: u64) -> Self {
        Self {
            requests_per_minute,
            burst,
            clients: Arc::new(std::sync::Mutex::new(HashMap::new())),
        }
    }

    fn check_rate_limit(&self, client_id: &str) -> bool {
        let now = Instant::now();
        let window = Duration::from_secs(60);
        let max_requests = self.requests_per_minute + self.burst;

        let mut clients = self.clients.lock().unwrap();
        let client = clients.entry(client_id.to_string()).or_insert(ClientState {
            count: 0,
            window_start: now,
        });

        if now.duration_since(client.window_start) > window {
            client.count = 1;
            client.window_start = now;
            true
        } else if client.count < max_requests {
            client.count += 1;
            true
        } else {
            false
        }
    }
}

static LIMITER: LazyLock<RateLimitMiddleware> = LazyLock::new(|| RateLimitMiddleware::new(60, 10));

#[laravel::http::middleware]
pub async fn rate_limit_middleware(request: Request, next: Next) -> laravel::Result<Response> {
    let client_id = request.ip().to_string();

    if !LIMITER.check_rate_limit(&client_id) {
        return Err(laravel::abort(429));
    }

    Ok(next.run(request).await)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_rate_plus_burst_then_blocks() {
        let limiter = RateLimitMiddleware::new(5, 2);
        for _ in 0..7 {
            assert!(limiter.check_rate_limit("client"));
        }
        assert!(!limiter.check_rate_limit("client"));
        assert!(limiter.check_rate_limit("other"));
    }
}
