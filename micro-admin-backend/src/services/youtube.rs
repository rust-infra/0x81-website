//! yt-dlp integration for YouTube captions and shared audio cache.

use std::{
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};

use tokio::{fs, process::Command, time::timeout};
use uuid::Uuid;

use crate::{
    config::Config,
    domain::{AppError, Message, MessageKey, YoutubeCaptionsResponse},
};

const AUDIO_EXTENSIONS: &[&str] = &["mp3", "m4a", "webm", "opus", "ogg"];

pub fn parse_youtube_video_id(url: &str) -> Result<String, AppError> {
    let url = url.trim();
    if url.is_empty() {
        return Err(AppError::bad_request(Message::new(
            MessageKey::YoutubeUrlRequired,
        )));
    }
    if let Some(rest) = url
        .strip_prefix("https://youtu.be/")
        .or_else(|| url.strip_prefix("http://youtu.be/"))
    {
        let id = rest.split(['?', '&', '/']).next().unwrap_or("").trim();
        if is_video_id(id) {
            return Ok(id.to_string());
        }
    }
    if let Some(index) = url.find('?') {
        for pair in url[index + 1..].split('&') {
            let mut parts = pair.splitn(2, '=');
            if parts.next() == Some("v")
                && let Some(id) = parts.next()
            {
                let id = id.trim();
                if is_video_id(id) {
                    return Ok(id.to_string());
                }
            }
        }
    }
    for marker in ["/embed/", "/shorts/", "/live/"] {
        if let Some(position) = url.find(marker) {
            let rest = &url[position + marker.len()..];
            let id = rest.split(['?', '&', '/']).next().unwrap_or("").trim();
            if is_video_id(id) {
                return Ok(id.to_string());
            }
        }
    }
    Err(AppError::bad_request(Message::new(
        MessageKey::InvalidYoutubeUrl,
    )))
}

fn is_video_id(id: &str) -> bool {
    (6..=20).contains(&id.len())
        && id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '_' | '-'))
}

pub fn strip_vtt(content: &str) -> String {
    let mut output = String::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty()
            || line.starts_with("WEBVTT")
            || line.starts_with("NOTE")
            || line.starts_with("Kind:")
            || line.starts_with("Language:")
            || line.contains("-->")
            || line.chars().all(|character| character.is_ascii_digit())
        {
            continue;
        }
        let cleaned = strip_html_tags(line);
        if !cleaned.is_empty() {
            if !output.is_empty() {
                output.push(' ');
            }
            output.push_str(&cleaned);
        }
    }
    output.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn strip_html_tags(value: &str) -> String {
    let mut output = String::new();
    let mut in_tag = false;
    for character in value.chars() {
        match character {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => output.push(character),
            _ => {}
        }
    }
    output.replace("&amp;", "&").replace("&#39;", "'")
}

#[derive(Debug, Clone)]
pub struct YoutubeService {
    config: Config,
}

impl YoutubeService {
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    pub async fn fetch_captions(
        &self,
        url: &str,
        proxy: Option<&str>,
    ) -> Result<YoutubeCaptionsResponse, AppError> {
        let video_id = parse_youtube_video_id(url)?;
        let source_url = format!("https://www.youtube.com/watch?v={video_id}");
        if stub_enabled() {
            return Ok(stub_captions(&video_id, &source_url));
        }
        let proxy = normalize_proxy(proxy);
        let tmp = tempfile_dir(&video_id).await?;
        let outtmpl = tmp.join("%(id)s.%(ext)s");
        let meta = self
            .run_meta(&source_url, proxy.as_deref())
            .await
            .inspect_err(|_| {
                let _ = std::fs::remove_dir_all(&tmp);
            })?;
        self.run_subs(&source_url, &outtmpl, proxy.as_deref())
            .await?;
        let (language, caption_path) = find_caption_file(&tmp, &video_id).await?;
        let raw = fs::read_to_string(&caption_path)
            .await
            .map_err(|error| AppError::internal(format!("read caption file: {error}")))?;
        let caption_text = strip_vtt(&raw);
        let _ = fs::remove_dir_all(&tmp).await;
        if caption_text.trim().is_empty() {
            return Err(AppError::bad_request(Message::new(
                MessageKey::YoutubeNoCaptions,
            )));
        }
        Ok(YoutubeCaptionsResponse {
            video_id,
            title: meta.title,
            duration_sec: meta.duration_sec,
            channel: meta.channel,
            thumbnail: meta.thumbnail,
            language,
            caption_text,
            source_url,
        })
    }

    pub async fn ensure_audio_cached(
        &self,
        video_id: &str,
        proxy: Option<&str>,
    ) -> Result<PathBuf, AppError> {
        if !is_video_id(video_id) {
            return Err(AppError::bad_request(
                Message::new(MessageKey::FieldOneOf)
                    .arg("field", "video_id")
                    .arg("allowed", "valid YouTube video id"),
            ));
        }
        let cache = PathBuf::from(&self.config.cache_dir);
        fs::create_dir_all(&cache)
            .await
            .map_err(|error| AppError::internal(format!("create cache dir: {error}")))?;
        for extension in AUDIO_EXTENSIONS {
            let path = cache.join(format!("{video_id}.{extension}"));
            if path.exists() {
                return Ok(path);
            }
        }
        let temp_audio = self.download_audio(video_id, proxy).await?;
        let extension = temp_audio
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or("mp3");
        let target = cache.join(format!("{video_id}.{extension}"));
        if fs::rename(&temp_audio, &target).await.is_err() {
            fs::copy(&temp_audio, &target)
                .await
                .map_err(|error| AppError::internal(format!("copy audio into cache: {error}")))?;
        }
        if let Some(parent) = temp_audio.parent() {
            let _ = fs::remove_dir_all(parent).await;
        }
        Ok(target)
    }

    pub async fn cached_audio_path(&self, video_id: &str) -> Option<PathBuf> {
        let cache = Path::new(&self.config.cache_dir);
        for extension in AUDIO_EXTENSIONS {
            let path = cache.join(format!("{video_id}.{extension}"));
            if path.exists() {
                return Some(path);
            }
        }
        None
    }

    async fn run_meta(&self, url: &str, proxy: Option<&str>) -> Result<YtMeta, AppError> {
        let mut command = Command::new(&self.config.ytdlp_path);
        command.args([
            "--skip-download",
            "--no-warnings",
            "--print",
            "%(title)s\n%(duration)s\n%(channel)s\n%(thumbnail)s",
            url,
        ]);
        apply_proxy_args(&mut command, proxy);
        let output = timeout(
            Duration::from_secs(90),
            command
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .output(),
        )
        .await
        .map_err(|_| {
            AppError::unavailable(
                Message::new(MessageKey::YoutubeToolTimedOut).arg("operation", "fetching metadata"),
            )
        })?
        .map_err(|error| AppError::internal(format!("spawn yt-dlp: {error}")))?;
        if !output.status.success() {
            return Err(ytdlp_error(&output.stderr, "fetching metadata"));
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut lines = stdout
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty());
        let title = lines.next().unwrap_or("YouTube Video").to_string();
        let duration_sec = lines.next().and_then(|value| value.parse::<i64>().ok());
        let channel = lines
            .next()
            .map(str::to_string)
            .filter(|value| !value.is_empty());
        let thumbnail = lines
            .next()
            .map(str::to_string)
            .filter(|value| !value.is_empty());
        Ok(YtMeta {
            title,
            duration_sec,
            channel,
            thumbnail,
        })
    }

    async fn run_subs(
        &self,
        url: &str,
        outtmpl: &Path,
        proxy: Option<&str>,
    ) -> Result<(), AppError> {
        let mut last_error = None;
        for language in ["en-orig", "en"] {
            let mut command = Command::new(&self.config.ytdlp_path);
            command.args([
                "--skip-download",
                "--write-auto-sub",
                "--sub-langs",
                language,
                "--sub-format",
                "vtt/best",
                "--ignore-no-formats-error",
                "--sleep-interval",
                "2",
                "-o",
                outtmpl.to_str().unwrap_or("%(id)s"),
                url,
            ]);
            apply_proxy_args(&mut command, proxy);
            let output = timeout(
                Duration::from_secs(180),
                command
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .output(),
            )
            .await;
            match output {
                Ok(Ok(output))
                    if output.status.success() && caption_files_present(outtmpl).await =>
                {
                    return Ok(());
                }
                Ok(Ok(output)) => {
                    last_error = Some(ytdlp_error(&output.stderr, "fetching captions"))
                }
                Ok(Err(error)) => {
                    last_error = Some(AppError::internal(format!("spawn yt-dlp: {error}")))
                }
                Err(_) => {
                    last_error = Some(AppError::unavailable(
                        Message::new(MessageKey::YoutubeToolTimedOut)
                            .arg("operation", "fetching captions"),
                    ))
                }
            }
        }
        Err(last_error.unwrap_or_else(|| {
            AppError::bad_request(Message::new(MessageKey::YoutubeNoEnglishCaptions))
        }))
    }

    async fn download_audio(
        &self,
        video_id: &str,
        proxy: Option<&str>,
    ) -> Result<PathBuf, AppError> {
        let source_url = format!("https://www.youtube.com/watch?v={video_id}");
        if stub_enabled() {
            let dir = tempfile_dir(video_id).await?;
            let path = dir.join(format!("{video_id}.mp3"));
            fs::write(&path, b"stub-audio")
                .await
                .map_err(|error| AppError::internal(format!("write stub audio: {error}")))?;
            return Ok(path);
        }
        let tmp = tempfile_dir(video_id).await?;
        let outtmpl = tmp.join("%(id)s.%(ext)s");
        let mut command = Command::new(&self.config.ytdlp_path);
        command.args([
            "-f",
            "bestaudio",
            "--no-playlist",
            "-o",
            outtmpl.to_str().unwrap_or("%(id)s.%(ext)s"),
            &source_url,
        ]);
        apply_proxy_args(&mut command, proxy);
        let output = timeout(
            Duration::from_secs(300),
            command
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .output(),
        )
        .await
        .map_err(|_| {
            AppError::unavailable(
                Message::new(MessageKey::YoutubeToolTimedOut).arg("operation", "fetching audio"),
            )
        })?
        .map_err(|error| AppError::internal(format!("spawn yt-dlp: {error}")))?;
        if !output.status.success() {
            let _ = fs::remove_dir_all(&tmp).await;
            return Err(ytdlp_error(&output.stderr, "fetching audio"));
        }
        for extension in AUDIO_EXTENSIONS {
            let path = tmp.join(format!("{video_id}.{extension}"));
            if path.exists() {
                return Ok(path);
            }
        }
        let _ = fs::remove_dir_all(&tmp).await;
        Err(AppError::bad_request(Message::new(
            MessageKey::YoutubeNoAudio,
        )))
    }
}

struct YtMeta {
    title: String,
    duration_sec: Option<i64>,
    channel: Option<String>,
    thumbnail: Option<String>,
}

fn stub_enabled() -> bool {
    ["ADMIN_COLLECT_STUB", "MOYAN_COLLECT_STUB"]
        .iter()
        .any(|key| {
            matches!(
                std::env::var(key).as_deref(),
                Ok("1") | Ok("true") | Ok("TRUE")
            )
        })
}

fn stub_captions(video_id: &str, source_url: &str) -> YoutubeCaptionsResponse {
    YoutubeCaptionsResponse {
        video_id: video_id.to_string(),
        title: format!("Stub title for {video_id}"),
        duration_sec: Some(120),
        channel: Some("Stub Channel".into()),
        thumbnail: Some(format!("https://i.ytimg.com/vi/{video_id}/hqdefault.jpg")),
        language: "en".into(),
        caption_text: "Hello everyone and welcome to this English lesson. Today we discuss persistence, resilience, and curiosity. Consistency compounds over time.".into(),
        source_url: source_url.to_string(),
    }
}

pub fn normalize_proxy(proxy: Option<&str>) -> Option<String> {
    let from_request = proxy
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    if from_request.is_some() {
        return from_request;
    }
    [
        "ADMIN_YTDLP_PROXY",
        "MOYAN_YTDLP_PROXY",
        "HTTPS_PROXY",
        "https_proxy",
        "HTTP_PROXY",
        "http_proxy",
    ]
    .iter()
    .find_map(|key| {
        std::env::var(key)
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
    })
}

pub fn audio_content_type_for_path(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("m4a") => "audio/mp4",
        Some("webm") => "audio/webm",
        Some("opus") | Some("ogg") => "audio/ogg",
        _ => "audio/mpeg",
    }
}

fn apply_proxy_args(command: &mut Command, proxy: Option<&str>) {
    if let Some(proxy) = proxy.map(str::trim).filter(|value| !value.is_empty()) {
        command.args(["--proxy", proxy]);
    }
}

fn ytdlp_error(stderr: &[u8], operation: &str) -> AppError {
    let detail = String::from_utf8_lossy(stderr);
    let detail = detail.lines().last().unwrap_or("unknown error");
    AppError::unavailable(
        Message::new(MessageKey::YoutubeToolFailed)
            .arg("operation", operation)
            .arg("detail", detail),
    )
}

async fn tempfile_dir(video_id: &str) -> Result<PathBuf, AppError> {
    let dir = std::env::temp_dir().join(format!(
        "micro-admin-yt-{video_id}-{}",
        Uuid::new_v4().simple()
    ));
    fs::create_dir_all(&dir)
        .await
        .map_err(|error| AppError::internal(format!("create temp dir: {error}")))?;
    Ok(dir)
}

async fn caption_files_present(outtmpl: &Path) -> bool {
    let Some(dir) = outtmpl.parent() else {
        return false;
    };
    let Ok(mut entries) = fs::read_dir(dir).await else {
        return false;
    };
    while let Ok(Some(entry)) = entries.next_entry().await {
        if let Some(name) = entry.file_name().to_str()
            && (name.ends_with(".vtt") || name.ends_with(".srt"))
        {
            return true;
        }
    }
    false
}

async fn find_caption_file(dir: &Path, video_id: &str) -> Result<(String, PathBuf), AppError> {
    let mut entries = fs::read_dir(dir)
        .await
        .map_err(|error| AppError::internal(format!("list caption dir: {error}")))?;
    let mut candidates = Vec::new();
    while let Some(entry) = entries
        .next_entry()
        .await
        .map_err(|error| AppError::internal(format!("read caption dir: {error}")))?
    {
        let path = entry.path();
        let name = path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("")
            .to_string();
        if !(name.ends_with(".vtt") || name.ends_with(".srt")) || !name.starts_with(video_id) {
            continue;
        }
        let language = name
            .trim_start_matches(video_id)
            .trim_start_matches('.')
            .trim_end_matches(".vtt")
            .trim_end_matches(".srt")
            .to_string();
        candidates.push((language, path));
    }
    candidates.sort_by(|left, right| left.0.cmp(&right.0));
    candidates
        .into_iter()
        .next()
        .ok_or_else(|| AppError::bad_request(Message::new(MessageKey::YoutubeNoCaptions)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_common_youtube_urls() {
        assert_eq!(
            parse_youtube_video_id("https://youtu.be/dQw4w9WgXcQ?t=1").unwrap(),
            "dQw4w9WgXcQ"
        );
        assert_eq!(
            parse_youtube_video_id("https://www.youtube.com/watch?v=dQw4w9WgXcQ").unwrap(),
            "dQw4w9WgXcQ"
        );
        assert_eq!(
            parse_youtube_video_id("https://www.youtube.com/shorts/abc1234").unwrap(),
            "abc1234"
        );
    }

    #[test]
    fn strips_vtt_markup() {
        let vtt = "WEBVTT\n\n00:00:00.000 --> 00:00:02.000\nHello <b>world</b>\n";
        assert_eq!(strip_vtt(vtt), "Hello world");
    }
}
