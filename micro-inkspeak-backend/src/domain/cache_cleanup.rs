//! Periodic cleanup for the shared podcast cache volume (`PODCAST_CACHE_DIR`).

use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

use crate::domain::podcast::DEFAULT_PODCAST_CACHE_DIR;

const DEFAULT_MAX_AGE_DAYS: u64 = 7;
const DEFAULT_MAX_BYTES: u64 = 1024 * 1024 * 1024;
const DEFAULT_INTERVAL_SECS: u64 = 6 * 60 * 60;
const MIN_CAP_PRUNE_AGE: Duration = Duration::from_secs(10 * 60);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CachePruneConfig {
    pub cache_dir: PathBuf,
    pub max_age: Duration,
    pub max_bytes: u64,
    pub interval: Duration,
}

impl CachePruneConfig {
    pub fn from_env() -> Self {
        Self::from_lookup(|name| std::env::var(name).ok())
    }

    fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Self {
        let cache_dir = lookup("PODCAST_CACHE_DIR")
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(DEFAULT_PODCAST_CACHE_DIR));
        let max_age_days = parse_u64(&lookup, "PODCAST_CACHE_MAX_AGE_DAYS", DEFAULT_MAX_AGE_DAYS);
        let max_bytes = parse_u64(&lookup, "PODCAST_CACHE_MAX_BYTES", DEFAULT_MAX_BYTES);
        let interval_secs = parse_u64(
            &lookup,
            "PODCAST_CACHE_PRUNE_INTERVAL_SECS",
            DEFAULT_INTERVAL_SECS,
        );
        Self {
            cache_dir,
            max_age: Duration::from_secs(max_age_days.saturating_mul(24 * 60 * 60)),
            max_bytes,
            interval: Duration::from_secs(interval_secs),
        }
    }

    pub fn enabled(&self) -> bool {
        !self.interval.is_zero() && (!self.max_age.is_zero() || self.max_bytes > 0)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CachePruneReport {
    pub scanned_files: usize,
    pub scanned_bytes: u64,
    pub removed_files: usize,
    pub removed_bytes: u64,
    pub remaining_files: usize,
    pub remaining_bytes: u64,
    pub still_over_cap: bool,
}

/// Runs an immediate cleanup and then repeats every `config.interval`.
pub async fn run_podcast_cache_pruner(config: CachePruneConfig) {
    if !config.enabled() {
        tracing::info!(
            cache_dir = %config.cache_dir.display(),
            "podcast cache cleanup disabled"
        );
        return;
    }
    loop {
        let task_config = config.clone();
        match tokio::task::spawn_blocking(move || {
            prune_podcast_cache(&task_config, SystemTime::now())
        })
        .await
        {
            Ok(Ok(report)) => log_report(&config.cache_dir, &report),
            Ok(Err(error)) => tracing::warn!(
                cache_dir = %config.cache_dir.display(),
                error = %error,
                "podcast cache cleanup failed"
            ),
            Err(error) => tracing::warn!(
                cache_dir = %config.cache_dir.display(),
                error = %error,
                "podcast cache cleanup task failed"
            ),
        }
        tokio::time::sleep(config.interval).await;
    }
}

fn prune_podcast_cache(config: &CachePruneConfig, now: SystemTime) -> io::Result<CachePruneReport> {
    let entries = match fs::read_dir(&config.cache_dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(CachePruneReport::default());
        }
        Err(error) => return Err(error),
    };

    let mut files = Vec::new();
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                tracing::warn!(
                    cache_dir = %config.cache_dir.display(),
                    error = %error,
                    "read podcast cache directory entry failed"
                );
                continue;
            }
        };
        let file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(error) => {
                tracing::warn!(
                    path = %entry.path().display(),
                    error = %error,
                    "stat podcast cache entry failed"
                );
                continue;
            }
        };
        if !file_type.is_file() {
            continue;
        }
        let metadata = match entry.metadata() {
            Ok(metadata) => metadata,
            Err(error) => {
                tracing::warn!(
                    path = %entry.path().display(),
                    error = %error,
                    "stat podcast cache file failed"
                );
                continue;
            }
        };
        let Ok(modified) = metadata.modified() else {
            tracing::warn!(
                path = %entry.path().display(),
                "podcast cache file has no mtime"
            );
            continue;
        };
        files.push(CacheFile {
            path: entry.path(),
            size: metadata.len(),
            modified,
        });
    }

    let scanned_files = files.len();
    let scanned_bytes = files
        .iter()
        .fold(0u64, |total, file| total.saturating_add(file.size));
    let mut total_bytes = scanned_bytes;
    let mut removed_files = 0usize;
    let mut removed_bytes = 0u64;

    let age_cutoff = if config.max_age.is_zero() {
        None
    } else {
        now.checked_sub(config.max_age)
    };
    let mut survivors = Vec::new();
    for file in files {
        let expired = age_cutoff.is_some_and(|cutoff| file.modified < cutoff);
        if !expired {
            survivors.push(file);
            continue;
        }
        match fs::remove_file(&file.path) {
            Ok(()) => {
                removed_files += 1;
                removed_bytes = removed_bytes.saturating_add(file.size);
                total_bytes = total_bytes.saturating_sub(file.size);
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                total_bytes = total_bytes.saturating_sub(file.size);
            }
            Err(error) => {
                tracing::warn!(
                    path = %file.path.display(),
                    error = %error,
                    "remove expired podcast cache file failed"
                );
                survivors.push(file);
            }
        }
    }

    if config.max_bytes > 0 && total_bytes > config.max_bytes {
        survivors.sort_by_key(|file| file.modified);
        let mut kept = Vec::new();
        for file in survivors {
            if total_bytes > config.max_bytes {
                let age = now.duration_since(file.modified).unwrap_or(Duration::ZERO);
                if age >= MIN_CAP_PRUNE_AGE {
                    match fs::remove_file(&file.path) {
                        Ok(()) => {
                            removed_files += 1;
                            removed_bytes = removed_bytes.saturating_add(file.size);
                            total_bytes = total_bytes.saturating_sub(file.size);
                            continue;
                        }
                        Err(error) if error.kind() == io::ErrorKind::NotFound => {
                            total_bytes = total_bytes.saturating_sub(file.size);
                            continue;
                        }
                        Err(error) => tracing::warn!(
                            path = %file.path.display(),
                            error = %error,
                            "remove oversized podcast cache file failed"
                        ),
                    }
                }
            }
            kept.push(file);
        }
        survivors = kept;
    }

    Ok(CachePruneReport {
        scanned_files,
        scanned_bytes,
        removed_files,
        removed_bytes,
        remaining_files: survivors.len(),
        remaining_bytes: total_bytes,
        still_over_cap: config.max_bytes > 0 && total_bytes > config.max_bytes,
    })
}

struct CacheFile {
    path: PathBuf,
    size: u64,
    modified: SystemTime,
}

fn parse_u64(lookup: &impl Fn(&str) -> Option<String>, name: &'static str, default: u64) -> u64 {
    let Some(raw) = lookup(name)
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
    else {
        return default;
    };
    match raw.parse::<u64>() {
        Ok(value) => value,
        Err(_) => {
            tracing::warn!(
                variable = name,
                value = %raw,
                default,
                "invalid podcast cache cleanup setting; using default"
            );
            default
        }
    }
}

fn log_report(cache_dir: &Path, report: &CachePruneReport) {
    if report.still_over_cap {
        tracing::warn!(
            cache_dir = %cache_dir.display(),
            scanned_files = report.scanned_files,
            scanned_bytes = report.scanned_bytes,
            removed_files = report.removed_files,
            removed_bytes = report.removed_bytes,
            remaining_files = report.remaining_files,
            remaining_bytes = report.remaining_bytes,
            "podcast cache cleanup finished above size cap; recent files kept"
        );
    } else if report.removed_files > 0 {
        tracing::info!(
            cache_dir = %cache_dir.display(),
            scanned_files = report.scanned_files,
            scanned_bytes = report.scanned_bytes,
            removed_files = report.removed_files,
            removed_bytes = report.removed_bytes,
            remaining_files = report.remaining_files,
            remaining_bytes = report.remaining_bytes,
            "pruned podcast cache"
        );
    } else {
        tracing::debug!(
            cache_dir = %cache_dir.display(),
            scanned_files = report.scanned_files,
            scanned_bytes = report.scanned_bytes,
            "podcast cache cleanup found nothing to remove"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{File, FileTimes};

    fn test_dir() -> PathBuf {
        std::env::temp_dir().join(format!(
            "micro-inkspeak-cache-cleanup-{}",
            uuid::Uuid::new_v4()
        ))
    }

    fn write_cache_file(path: &Path, size: u64, modified: SystemTime) {
        fs::write(path, vec![b'x'; usize::try_from(size).expect("size")]).expect("write");
        let file = File::options().write(true).open(path).expect("open");
        file.set_times(FileTimes::new().set_modified(modified))
            .expect("set mtime");
    }

    fn config(cache_dir: PathBuf, max_age: Duration, max_bytes: u64) -> CachePruneConfig {
        CachePruneConfig {
            cache_dir,
            max_age,
            max_bytes,
            interval: Duration::from_secs(60),
        }
    }

    #[test]
    fn reads_cache_cleanup_defaults_and_overrides() {
        let defaults = CachePruneConfig::from_lookup(|_| None);
        assert_eq!(defaults.cache_dir, PathBuf::from(DEFAULT_PODCAST_CACHE_DIR));
        assert_eq!(defaults.max_age, Duration::from_secs(7 * 86_400));
        assert_eq!(defaults.max_bytes, DEFAULT_MAX_BYTES);
        assert_eq!(defaults.interval, Duration::from_secs(6 * 3_600));
        assert!(defaults.enabled());

        let overrides = CachePruneConfig::from_lookup(|name| match name {
            "PODCAST_CACHE_DIR" => Some("/data/podcast".to_owned()),
            "PODCAST_CACHE_MAX_AGE_DAYS" => Some("0".to_owned()),
            "PODCAST_CACHE_MAX_BYTES" => Some("4096".to_owned()),
            "PODCAST_CACHE_PRUNE_INTERVAL_SECS" => Some("60".to_owned()),
            _ => None,
        });
        assert_eq!(overrides.cache_dir, PathBuf::from("/data/podcast"));
        assert_eq!(overrides.max_age, Duration::ZERO);
        assert_eq!(overrides.max_bytes, 4096);
        assert_eq!(overrides.interval, Duration::from_secs(60));
        assert!(overrides.enabled());

        let disabled = CachePruneConfig::from_lookup(|name| {
            (name == "PODCAST_CACHE_PRUNE_INTERVAL_SECS").then(|| "0".to_owned())
        });
        assert!(!disabled.enabled());
    }

    #[test]
    fn removes_expired_files_and_keeps_fresh_ones() {
        let dir = test_dir();
        fs::create_dir_all(&dir).expect("mkdir");
        let now = SystemTime::now();
        let old = now - Duration::from_secs(10 * 86_400);
        let fresh = now - Duration::from_secs(60);
        write_cache_file(&dir.join("old.mp3"), 10, old);
        write_cache_file(&dir.join("fresh.mp3"), 20, fresh);

        let report = prune_podcast_cache(
            &config(dir.clone(), Duration::from_secs(7 * 86_400), 0),
            now,
        )
        .expect("prune");
        assert_eq!(report.scanned_files, 2);
        assert_eq!(report.removed_files, 1);
        assert_eq!(report.removed_bytes, 10);
        assert_eq!(report.remaining_files, 1);
        assert_eq!(report.remaining_bytes, 20);
        assert!(!report.still_over_cap);
        assert!(!dir.join("old.mp3").exists());
        assert!(dir.join("fresh.mp3").exists());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn enforces_size_cap_oldest_first() {
        let dir = test_dir();
        fs::create_dir_all(&dir).expect("mkdir");
        let now = SystemTime::now();
        write_cache_file(
            &dir.join("a.mp3"),
            10,
            now - Duration::from_secs(3 * 86_400),
        );
        write_cache_file(
            &dir.join("b.mp3"),
            20,
            now - Duration::from_secs(2 * 86_400),
        );
        write_cache_file(&dir.join("c.mp3"), 30, now - Duration::from_secs(86_400));

        let report =
            prune_podcast_cache(&config(dir.clone(), Duration::ZERO, 35), now).expect("prune");
        assert_eq!(report.removed_files, 2);
        assert_eq!(report.removed_bytes, 30);
        assert_eq!(report.remaining_files, 1);
        assert_eq!(report.remaining_bytes, 30);
        assert!(!report.still_over_cap);
        assert!(!dir.join("a.mp3").exists());
        assert!(!dir.join("b.mp3").exists());
        assert!(dir.join("c.mp3").exists());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn size_cap_does_not_remove_recently_written_files() {
        let dir = test_dir();
        fs::create_dir_all(&dir).expect("mkdir");
        let now = SystemTime::now();
        write_cache_file(&dir.join("old.mp3"), 10, now - Duration::from_secs(86_400));
        write_cache_file(&dir.join("recent.mp3"), 30, now - Duration::from_secs(60));

        let report =
            prune_podcast_cache(&config(dir.clone(), Duration::ZERO, 25), now).expect("prune");
        assert_eq!(report.removed_files, 1);
        assert_eq!(report.remaining_files, 1);
        assert_eq!(report.remaining_bytes, 30);
        assert!(report.still_over_cap);
        assert!(!dir.join("old.mp3").exists());
        assert!(dir.join("recent.mp3").exists());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn missing_cache_dir_is_a_noop() {
        let dir = test_dir();
        let report = prune_podcast_cache(
            &config(dir, Duration::from_secs(86_400), 1024),
            SystemTime::now(),
        )
        .expect("prune");
        assert_eq!(report, CachePruneReport::default());
    }
}
