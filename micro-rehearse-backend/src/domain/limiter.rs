//! Per-user in-process sliding-window rate limiter.

use std::{collections::HashMap, sync::Mutex, time::Instant};

#[derive(Default)]
pub struct RateLimiter {
    windows: Mutex<HashMap<String, (Instant, u32)>>,
}

impl RateLimiter {
    pub fn allow(&self, user_id: &str, limit: u32) -> bool {
        let now = Instant::now();
        let mut windows = self.windows.lock().expect("rate limiter lock");
        if windows.len() > 1024 {
            windows.retain(|_, (start, _)| now.duration_since(*start).as_secs() < 60);
        }
        let (start, count) = windows.get(user_id).copied().unwrap_or((now, 0));
        let (start, count) = if now.duration_since(start).as_secs() >= 60 {
            (now, 0)
        } else {
            (start, count)
        };
        if count >= limit {
            windows.insert(user_id.to_owned(), (start, count));
            return false;
        }
        windows.insert(user_id.to_owned(), (start, count + 1));
        true
    }
}
