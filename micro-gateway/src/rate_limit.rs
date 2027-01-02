//! Redis-backed per `(service, method, userId)` fixed-window rate limiting.

use std::{
    collections::HashMap,
    fmt,
    sync::{Arc, LazyLock, Mutex},
    time::{Duration, Instant},
};

use redis::{
    Script,
    aio::{ConnectionManager, ConnectionManagerConfig},
};

const REDIS_CONNECT_TIMEOUT: Duration = Duration::from_secs(2);
const REDIS_RESPONSE_TIMEOUT: Duration = Duration::from_secs(2);
const REDIS_RETRY_DELAY: Duration = Duration::from_millis(100);
const REDIS_MAX_RETRY_DELAY: Duration = Duration::from_millis(500);
const KEY_PREFIX: &str = "micro-gateway:rate-limit";

static CONSUME_SCRIPT: LazyLock<Script> = LazyLock::new(|| {
    Script::new(
        r"
local count = redis.call('INCR', KEYS[1])
if count == 1 or redis.call('PTTL', KEYS[1]) < 0 then
  redis.call('PEXPIRE', KEYS[1], ARGV[1])
end
return {count, redis.call('PTTL', KEYS[1])}
",
    )
});

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RateLimitRule {
    pub service: String,
    pub method: String,
    pub limit: u32,
    pub window_secs: u64,
    pub user_id: Option<String>,
}

impl RateLimitRule {
    #[must_use]
    pub fn new(
        service: impl Into<String>,
        method: impl Into<String>,
        limit: u32,
        window_secs: u64,
    ) -> Self {
        Self {
            service: normalize_pattern(service.into()),
            method: normalize_pattern(method.into()),
            limit,
            window_secs,
            user_id: None,
        }
    }

    #[must_use]
    pub fn for_user(mut self, user_id: impl Into<String>) -> Self {
        self.user_id = Some(normalize_pattern(user_id.into()));
        self
    }

    fn matches(&self, service: &str, method: &str, user_id: Option<&str>) -> bool {
        if !pattern_matches(&self.service, service) || !pattern_matches(&self.method, method) {
            return false;
        }
        match self.user_id.as_deref() {
            None | Some("*") => true,
            Some(expected) => user_id.is_some_and(|actual| pattern_matches(expected, actual)),
        }
    }
}

fn normalize_pattern(value: String) -> String {
    let trimmed = value.trim();
    if trimmed == "*" {
        "*".to_owned()
    } else {
        trimmed.to_ascii_lowercase()
    }
}

fn pattern_matches(pattern: &str, value: &str) -> bool {
    if pattern == "*" {
        return true;
    }
    let value = value.trim().to_ascii_lowercase();
    if let Some(rest) = pattern.strip_prefix('*') {
        if let Some(contains) = rest.strip_suffix('*') {
            return value.contains(contains);
        }
        return value.ends_with(rest);
    }
    if let Some(prefix) = pattern.strip_suffix('*') {
        return value.starts_with(prefix);
    }
    pattern.eq_ignore_ascii_case(&value)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RateLimitExceeded {
    pub retry_after_secs: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RateLimitOutcome {
    Allowed,
    Exceeded(RateLimitExceeded),
    Unavailable,
}

#[derive(Debug)]
pub struct RateLimitError {
    message: String,
}

impl fmt::Display for RateLimitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for RateLimitError {}

#[derive(Debug)]
struct Bucket {
    window_start: Instant,
    count: u32,
}

#[derive(Clone)]
enum RateLimitBackend {
    Redis(ConnectionManager),
    Memory(Arc<Mutex<HashMap<String, Bucket>>>),
}

#[derive(Clone)]
pub struct RateLimiter {
    rules: Arc<Vec<RateLimitRule>>,
    backend: RateLimitBackend,
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self {
            rules: Arc::new(Vec::new()),
            backend: RateLimitBackend::Memory(Arc::new(Mutex::new(HashMap::new()))),
        }
    }
}

impl RateLimiter {
    /// Connects the shared Redis backend used in production.
    ///
    /// When `rules` is empty the limiter stays disabled and does not open a
    /// Redis connection.
    pub async fn connect_redis(
        redis_url: &str,
        rules: Vec<RateLimitRule>,
    ) -> Result<Self, RateLimitError> {
        if rules.is_empty() {
            return Ok(Self::default());
        }
        let client = redis::Client::open(redis_url).map_err(|error| RateLimitError {
            message: error.to_string(),
        })?;
        let config = ConnectionManagerConfig::new()
            .set_connection_timeout(Some(REDIS_CONNECT_TIMEOUT))
            .set_response_timeout(Some(REDIS_RESPONSE_TIMEOUT))
            .set_number_of_retries(1)
            .set_min_delay(REDIS_RETRY_DELAY)
            .set_max_delay(REDIS_MAX_RETRY_DELAY);
        let connection = client
            .get_connection_manager_with_config(config)
            .await
            .map_err(|error| RateLimitError {
                message: error.to_string(),
            })?;
        Ok(Self {
            rules: Arc::new(rules),
            backend: RateLimitBackend::Redis(connection),
        })
    }

    /// In-process backend used by unit and integration tests.
    #[doc(hidden)]
    #[must_use]
    pub fn in_memory_for_tests(rules: Vec<RateLimitRule>) -> Self {
        Self {
            rules: Arc::new(rules),
            backend: RateLimitBackend::Memory(Arc::new(Mutex::new(HashMap::new()))),
        }
    }

    pub async fn check(
        &self,
        service: &str,
        method: &str,
        user_id: Option<&str>,
    ) -> RateLimitOutcome {
        let Some((rule_index, rule)) = self
            .rules
            .iter()
            .enumerate()
            .find(|(_, rule)| rule.matches(service, method, user_id))
        else {
            return RateLimitOutcome::Allowed;
        };
        let key = bucket_key(rule_index, service, method, user_id);
        let window_ms = rule.window_secs.saturating_mul(1000).max(1);
        match &self.backend {
            RateLimitBackend::Redis(connection) => {
                match consume_redis(connection, &key, window_ms).await {
                    Ok((count, ttl_ms)) => evaluate(rule.limit, count, ttl_ms),
                    Err(error) => {
                        tracing::warn!(%error, "redis rate limit command failed");
                        RateLimitOutcome::Unavailable
                    }
                }
            }
            RateLimitBackend::Memory(buckets) => {
                let longest_window = self
                    .rules
                    .iter()
                    .map(|rule| rule.window_secs)
                    .max()
                    .unwrap_or(60)
                    .max(1);
                check_memory(buckets, &key, rule.limit, rule.window_secs, longest_window)
            }
        }
    }
}

async fn consume_redis(
    connection: &ConnectionManager,
    key: &str,
    window_ms: u64,
) -> redis::RedisResult<(i64, i64)> {
    let mut connection = connection.clone();
    let window_ms = i64::try_from(window_ms).unwrap_or(i64::MAX);
    CONSUME_SCRIPT
        .key(key)
        .arg(window_ms)
        .invoke_async(&mut connection)
        .await
}

fn evaluate(limit: u32, count: i64, ttl_ms: i64) -> RateLimitOutcome {
    if count <= i64::from(limit) {
        return RateLimitOutcome::Allowed;
    }
    let ttl_ms = u64::try_from(ttl_ms).unwrap_or(0);
    RateLimitOutcome::Exceeded(RateLimitExceeded {
        retry_after_secs: ttl_ms.div_ceil(1000).max(1),
    })
}

fn check_memory(
    buckets: &Arc<Mutex<HashMap<String, Bucket>>>,
    key: &str,
    limit: u32,
    window_secs: u64,
    cleanup_window_secs: u64,
) -> RateLimitOutcome {
    let now = Instant::now();
    let window = Duration::from_secs(window_secs);
    let mut buckets = buckets.lock().expect("rate limiter lock");
    if buckets.len() > 4096 {
        let cleanup_window = Duration::from_secs(cleanup_window_secs);
        buckets.retain(|_, bucket| now.duration_since(bucket.window_start) < cleanup_window);
    }
    let bucket = buckets.entry(key.to_owned()).or_insert(Bucket {
        window_start: now,
        count: 0,
    });
    if now.duration_since(bucket.window_start) >= window {
        bucket.window_start = now;
        bucket.count = 0;
    }
    if bucket.count >= limit {
        let remaining = window.saturating_sub(now.duration_since(bucket.window_start));
        return RateLimitOutcome::Exceeded(RateLimitExceeded {
            retry_after_secs: remaining.as_secs().max(1),
        });
    }
    bucket.count += 1;
    RateLimitOutcome::Allowed
}

fn bucket_key(rule_index: usize, service: &str, method: &str, user_id: Option<&str>) -> String {
    let service = service.trim().to_ascii_lowercase();
    let method = method.trim().to_ascii_lowercase();
    let user_id = user_id.unwrap_or("-");
    format!(
        "{KEY_PREFIX}:{rule_index}:{}:{service}:{}:{method}:{}:{user_id}",
        service.len(),
        method.len(),
        user_id.len()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_service_method_and_user_patterns() {
        let rule = RateLimitRule::new("svc", "*.Translate", 1, 60).for_user("u1");
        assert!(rule.matches("svc", "Coach.Translate", Some("u1")));
        assert!(!rule.matches("svc", "Coach.Translate", Some("u2")));
        assert!(!rule.matches("svc", "Coach.Translate", None));
        assert!(!rule.matches("other", "Coach.Translate", Some("u1")));
        assert!(!rule.matches("svc", "Coach.Turn", Some("u1")));

        let any_user = RateLimitRule::new("*", "PodcastService.*", 2, 60);
        assert!(any_user.matches("micro-inkspeak-backend", "PodcastService.Get", None));
        assert!(!any_user.matches("micro-inkspeak-backend", "CoachService.Get", None));
    }

    #[test]
    fn bucket_key_separates_rule_service_method_and_user() {
        let key = bucket_key(0, "svc", "Service.Method", Some("user-1"));
        assert_ne!(key, bucket_key(1, "svc", "Service.Method", Some("user-1")));
        assert_ne!(
            key,
            bucket_key(0, "other", "Service.Method", Some("user-1"))
        );
        assert_ne!(key, bucket_key(0, "svc", "Service.Other", Some("user-1")));
        assert_ne!(key, bucket_key(0, "svc", "Service.Method", Some("user-2")));
        assert!(key.starts_with("micro-gateway:rate-limit:0:"));
    }

    #[tokio::test]
    async fn memory_limiter_buckets_by_service_method_and_user() {
        let limiter = RateLimiter::in_memory_for_tests(vec![RateLimitRule::new(
            "svc",
            "Service.Method",
            2,
            60,
        )]);
        assert_eq!(
            limiter.check("svc", "Service.Method", Some("u1")).await,
            RateLimitOutcome::Allowed
        );
        assert_eq!(
            limiter.check("svc", "Service.Method", Some("u1")).await,
            RateLimitOutcome::Allowed
        );
        assert!(matches!(
            limiter.check("svc", "Service.Method", Some("u1")).await,
            RateLimitOutcome::Exceeded(RateLimitExceeded {
                retry_after_secs: 1..=60
            })
        ));
        assert_eq!(
            limiter.check("svc", "Service.Method", Some("u2")).await,
            RateLimitOutcome::Allowed
        );
        assert_eq!(
            limiter.check("svc", "Service.Other", Some("u1")).await,
            RateLimitOutcome::Allowed
        );
        assert_eq!(
            limiter.check("other", "Service.Method", Some("u1")).await,
            RateLimitOutcome::Allowed
        );
    }

    #[tokio::test]
    async fn redis_limiter_shares_counters_across_instances() {
        let Ok(redis_url) = std::env::var("GATEWAY_TEST_REDIS_URL") else {
            return;
        };
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time")
            .as_nanos();
        let service = format!("redis-test-{nonce}");
        let rule = RateLimitRule::new(&service, "Echo.Call", 2, 60);
        let first = RateLimiter::connect_redis(&redis_url, vec![rule.clone()])
            .await
            .expect("connect first limiter");
        let second = RateLimiter::connect_redis(&redis_url, vec![rule])
            .await
            .expect("connect second limiter");

        assert_eq!(
            first.check(&service, "Echo.Call", Some("user-1")).await,
            RateLimitOutcome::Allowed
        );
        assert_eq!(
            second.check(&service, "Echo.Call", Some("user-1")).await,
            RateLimitOutcome::Allowed
        );
        assert!(matches!(
            first.check(&service, "Echo.Call", Some("user-1")).await,
            RateLimitOutcome::Exceeded(RateLimitExceeded {
                retry_after_secs: 1..=60
            })
        ));
        assert_eq!(
            second.check(&service, "Echo.Call", Some("user-2")).await,
            RateLimitOutcome::Allowed
        );
    }
}
