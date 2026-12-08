use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use salvo::http::header::HeaderValue;
use salvo::http::StatusCode;
use salvo::prelude::*;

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

#[handler]
impl RateLimitMiddleware {
    async fn handle(
        &self,
        req: &mut Request,
        depot: &mut Depot,
        res: &mut Response,
        ctrl: &mut FlowCtrl,
    ) {
        let client_id = req
            .headers()
            .get("X-Forwarded-For")
            .and_then(|h| h.to_str().ok())
            .and_then(|s| s.split(',').next())
            .unwrap_or("unknown")
            .trim()
            .to_string();

        if !self.check_rate_limit(&client_id) {
            res.status_code(StatusCode::TOO_MANY_REQUESTS);
            res.render(Text::Plain("Rate limit exceeded"));
            ctrl.skip_rest();
            return;
        }

        let limit_value = HeaderValue::from(self.requests_per_minute + self.burst);
        res.headers_mut().insert("X-RateLimit-Limit", limit_value);

        ctrl.call_next(req, depot, res).await;
    }
}
