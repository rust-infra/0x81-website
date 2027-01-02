//! Daily quota service ported from `internal/coach/quota.go`.

use std::sync::Arc;

use chrono::{DateTime, Datelike, Duration, FixedOffset, NaiveDate, TimeZone, Utc};
use serde::{Deserialize, Serialize};

use crate::repository::Store;

use super::{AppError, MessageKey};

const QUOTA_SETTING_KEY: &str = "rehearse";
pub const DEFAULT_DAILY_TURN_LIMIT: u32 = 100;
pub const MAX_DAILY_TURN_LIMIT: u32 = 100_000;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct QuotaSettings {
    #[serde(default = "default_limit")]
    pub daily_turn_limit: u32,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
}

fn default_limit() -> u32 {
    DEFAULT_DAILY_TURN_LIMIT
}

fn default_enabled() -> bool {
    true
}

impl Default for QuotaSettings {
    fn default() -> Self {
        Self {
            daily_turn_limit: DEFAULT_DAILY_TURN_LIMIT,
            enabled: true,
        }
    }
}

impl QuotaSettings {
    pub fn clamp(mut self) -> Self {
        if self.daily_turn_limit > MAX_DAILY_TURN_LIMIT {
            self.daily_turn_limit = MAX_DAILY_TURN_LIMIT;
        }
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuotaSnapshot {
    pub limit: u32,
    pub used: u32,
    pub remaining: Option<u32>,
    pub resets_at: String,
    pub enabled: bool,
}

pub struct QuotaService {
    store: Arc<dyn Store>,
    now: Box<dyn Fn() -> DateTime<Utc> + Send + Sync>,
}

impl QuotaService {
    pub fn new(store: Arc<dyn Store>) -> Self {
        Self {
            store,
            now: Box::new(Utc::now),
        }
    }

    #[cfg(test)]
    pub fn with_now(
        store: Arc<dyn Store>,
        now: impl Fn() -> DateTime<Utc> + Send + Sync + 'static,
    ) -> Self {
        Self {
            store,
            now: Box::new(now),
        }
    }

    pub async fn settings(&self) -> Result<QuotaSettings, AppError> {
        let raw = self
            .store
            .setting_get(QUOTA_SETTING_KEY)
            .await
            .map_err(AppError::internal)?;
        let Some(raw) = raw else {
            return Ok(QuotaSettings::default());
        };
        match serde_json::from_str::<QuotaSettings>(&raw) {
            Ok(settings) => Ok(settings.clamp()),
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    "quota settings are not valid JSON; falling back to defaults"
                );
                Ok(QuotaSettings::default())
            }
        }
    }

    pub async fn snapshot(&self, user_id: &str) -> Result<QuotaSnapshot, AppError> {
        let settings = self.settings().await?;
        let now = (self.now)();
        let day = day_key(now);
        let used = self
            .store
            .usage_get(user_id, day)
            .await
            .map_err(AppError::internal)?;
        let remaining = if settings.daily_turn_limit == 0 {
            None
        } else {
            Some(settings.daily_turn_limit.saturating_sub(used))
        };
        Ok(QuotaSnapshot {
            limit: settings.daily_turn_limit,
            used,
            remaining,
            resets_at: resets_at(now),
            enabled: settings.enabled,
        })
    }

    pub async fn check_and_consume(&self, user_id: &str) -> Result<(), AppError> {
        let settings = self.settings().await?;
        let now = (self.now)();
        let day = day_key(now);
        if !settings.enabled || settings.daily_turn_limit == 0 {
            self.store
                .usage_increment(user_id, day)
                .await
                .map_err(AppError::internal)?;
            return Ok(());
        }
        let (_, consumed) = self
            .store
            .usage_try_consume(user_id, day, settings.daily_turn_limit)
            .await
            .map_err(AppError::internal)?;
        if consumed {
            return Ok(());
        }
        let current = self
            .store
            .usage_get(user_id, day)
            .await
            .map_err(AppError::internal)?
            .min(settings.daily_turn_limit);
        Err(AppError::too_many_requests(
            MessageKey::QuotaExceeded,
            "coach_quota_exceeded",
            [
                ("limit", settings.daily_turn_limit.to_string()),
                ("used", current.to_string()),
                ("resets_at", resets_at(now)),
            ],
        ))
    }
}

pub fn day_key(now: DateTime<Utc>) -> NaiveDate {
    let offset = FixedOffset::east_opt(8 * 3600).expect("valid UTC+8 offset");
    let local = now.with_timezone(&offset);
    NaiveDate::from_ymd_opt(local.year(), local.month(), local.day()).expect("valid date")
}

pub fn resets_at(now: DateTime<Utc>) -> String {
    let offset = FixedOffset::east_opt(8 * 3600).expect("valid UTC+8 offset");
    let local = now.with_timezone(&offset);
    let next_day = NaiveDate::from_ymd_opt(local.year(), local.month(), local.day())
        .expect("valid date")
        + Duration::days(1);
    let reset = offset
        .from_local_datetime(&next_day.and_hms_opt(0, 0, 0).expect("valid midnight"))
        .single()
        .expect("valid local midnight");
    reset.to_rfc3339()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_key_uses_utc_plus_eight() {
        let now = Utc
            .with_ymd_and_hms(2027, 1, 1, 16, 30, 0)
            .single()
            .expect("time");
        assert_eq!(
            day_key(now),
            NaiveDate::from_ymd_opt(2027, 1, 2).expect("date")
        );
        assert!(resets_at(now).starts_with("2027-01-03T00:00:00"));
    }
}
