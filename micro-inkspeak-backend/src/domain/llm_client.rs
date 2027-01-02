//! OpenAI-compatible chat completions client for vocabulary extraction.

use std::sync::Arc;

use serde::Deserialize;
use serde_json::json;

use crate::dao::LlmSettingsStored;
use crate::domain::app_error::AppError;

const TRANSLATE_CHUNK_CHARS: usize = 1_500;
const TRANSLATE_MAX_TOKENS: u32 = 8_192;
const TRANSLATE_MAX_CONCURRENCY: usize = 6;

#[derive(Debug, Deserialize)]
struct ChatCompletionResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Debug, Deserialize)]
struct ChatChoice {
    message: ChatMessage,
}

#[derive(Debug, Deserialize)]
struct ChatMessage {
    #[serde(default)]
    content: Option<MessageContent>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum MessageContent {
    Text(String),
    Parts(Vec<ContentPart>),
}

#[derive(Debug, Deserialize)]
struct ContentPart {
    #[serde(default)]
    text: Option<String>,
}

impl ChatMessage {
    fn text(&self) -> Option<String> {
        if let Some(content) = &self.content {
            match content {
                MessageContent::Text(s) if !s.trim().is_empty() => return Some(s.clone()),
                MessageContent::Parts(parts) => {
                    let joined: String = parts
                        .iter()
                        .filter_map(|p| p.text.as_deref())
                        .collect::<Vec<_>>()
                        .join("");
                    if !joined.trim().is_empty() {
                        return Some(joined);
                    }
                }
                MessageContent::Text(_) => {}
            }
        }
        None
    }
}

/// Translate English subtitle lines into Simplified Chinese via the configured
/// LLM. Lines are chunked so long transcripts stay within a safe window; the
/// result always has exactly one entry per input line (empty string when the
/// model omits one).
pub async fn translate_caption_lines(
    settings: &LlmSettingsStored,
    video_id: &str,
    title: &str,
    lines: &[String],
    proxy: Option<&str>,
) -> Result<Vec<String>, AppError> {
    if lines.is_empty() {
        return Ok(vec![]);
    }
    if stub_enabled() {
        return Ok(lines
            .iter()
            .map(|l| {
                if l.trim().is_empty() {
                    String::new()
                } else {
                    format!("【译】{l}")
                }
            })
            .collect::<Vec<_>>());
    }

    let chunks = translation_chunks(lines);
    let total = chunks.len();
    let line_total = lines.len();
    let mut out: Vec<String> = vec![String::new(); line_total];
    let mut tasks = tokio::task::JoinSet::new();
    let semaphore = Arc::new(tokio::sync::Semaphore::new(TRANSLATE_MAX_CONCURRENCY));
    let video_id_owned = video_id.to_string();
    let title_owned = title.to_string();
    for (chunk_index, (offset, chunk)) in chunks.into_iter().enumerate() {
        let settings = settings.clone();
        let proxy = proxy.map(str::to_string);
        let semaphore = Arc::clone(&semaphore);
        let video_id = video_id_owned.clone();
        let title = title_owned.clone();
        tasks.spawn(async move {
            translate_chunk_with_retry(
                &settings,
                &video_id,
                &title,
                chunk_index,
                total,
                line_total,
                offset,
                chunk,
                proxy.as_deref(),
                semaphore,
            )
            .await
        });
    }
    while let Some(joined) = tasks.join_next().await {
        let pairs =
            joined.map_err(|e| AppError::BadRequest(format!("translation task failed: {e}")))??;
        for (global, zh) in pairs {
            if global < out.len() {
                out[global] = zh;
            }
        }
    }
    Ok(out)
}

const TRANSLATE_SYSTEM_PROMPT: &str = r#"You translate English subtitle lines into natural, fluent Simplified Chinese.
Return ONLY a valid JSON object:
{"translations":[{"i":0,"zh":"..."}]}
Hard requirements:
- Translate EVERY line in the given segment, in order, exactly one entry per line.
- i is the zero-based index of the line within this segment.
- Keep each translation concise and natural for subtitle reading; do not omit or merge lines.
- Keep JSON compact, no markdown fences."#;

#[allow(clippy::too_many_arguments)]
async fn translate_chunk_with_retry(
    settings: &LlmSettingsStored,
    video_id: &str,
    title: &str,
    chunk_index: usize,
    total_chunks: usize,
    total_lines: usize,
    offset: usize,
    chunk: Vec<String>,
    proxy: Option<&str>,
    semaphore: Arc<tokio::sync::Semaphore>,
) -> Result<Vec<(usize, String)>, AppError> {
    let mut queue = std::collections::VecDeque::new();
    queue.push_back((offset, chunk));
    let mut pairs = Vec::new();
    while let Some((off, seg)) = queue.pop_front() {
        let joined = seg
            .iter()
            .enumerate()
            .map(|(j, l)| format!("{j}\t{l}"))
            .collect::<Vec<_>>()
            .join("\n");
        let user = format!(
            "Video id: {video_id}\nTitle: {title}\nSegment {chunk_index}/{total_chunks} of {total_lines} lines\nLines:\n{joined}"
        );
        match translate_chunk_attempt(settings, &user, proxy, Arc::clone(&semaphore)).await {
            Ok(mut p) => {
                for (i, _) in p.iter_mut() {
                    *i += off;
                }
                pairs.append(&mut p);
            }
            Err(_) if seg.len() > 1 => {
                // The model often truncates or only "thinks" on larger
                // segments; retry each half separately.
                let mid = seg.len() / 2;
                queue.push_back((off, seg[..mid].to_vec()));
                queue.push_back((off + mid, seg[mid..].to_vec()));
            }
            Err(e) => return Err(e),
        }
    }
    Ok(pairs)
}

async fn translate_chunk_attempt(
    settings: &LlmSettingsStored,
    user: &str,
    proxy: Option<&str>,
    semaphore: Arc<tokio::sync::Semaphore>,
) -> Result<Vec<(usize, String)>, AppError> {
    let _permit = semaphore
        .acquire()
        .await
        .map_err(|e| AppError::BadRequest(format!("translation concurrency: {e}")))?;
    let content = chat_completion(
        settings,
        TRANSLATE_SYSTEM_PROMPT,
        user,
        proxy,
        Some(TRANSLATE_MAX_TOKENS),
    )
    .await?;
    let parsed: serde_json::Value = serde_json::from_str(&content).map_err(|e| {
        AppError::BadRequest(format!(
            "translation response parse failed: {e}; body={}",
            content.chars().take(200).collect::<String>()
        ))
    })?;
    let entries = parsed
        .get("translations")
        .and_then(|v| v.as_array())
        .ok_or_else(|| AppError::BadRequest("translation missing translations array".into()))?;
    let mut pairs = Vec::with_capacity(entries.len());
    for entry in entries {
        let Some(i) = entry.get("i").and_then(|v| v.as_i64()) else {
            continue;
        };
        let Some(zh) = entry.get("zh").and_then(|v| v.as_str()) else {
            continue;
        };
        if i >= 0 {
            pairs.push((i as usize, zh.trim().to_string()));
        }
    }
    if pairs.is_empty() {
        return Err(AppError::BadRequest(
            "translation returned no usable entries".into(),
        ));
    }
    Ok(pairs)
}

/// Split caption lines into (offset, lines) chunks staying under
/// TRANSLATE_CHUNK_CHARS while keeping whole lines intact.
fn translation_chunks(lines: &[String]) -> Vec<(usize, Vec<String>)> {
    let mut chunks: Vec<(usize, Vec<String>)> = Vec::new();
    let mut offset = 0usize;
    let mut current: Vec<String> = Vec::new();
    let mut current_chars = 0usize;
    for (i, line) in lines.iter().enumerate() {
        let chars = line.chars().count() + 1;
        if !current.is_empty() && current_chars + chars > TRANSLATE_CHUNK_CHARS {
            chunks.push((offset, std::mem::take(&mut current)));
            offset = i;
            current_chars = 0;
        }
        current.push(line.clone());
        current_chars += chars;
    }
    if !current.is_empty() {
        chunks.push((offset, current));
    }
    chunks
}

fn opencode_headers(
    base_url: &str,
    session_id: &str,
    request_id: &str,
) -> std::collections::HashMap<&'static str, String> {
    if !base_url.to_ascii_lowercase().contains("opencode.ai") {
        return std::collections::HashMap::new();
    }
    std::collections::HashMap::from([
        ("x-opencode-session", session_id.to_string()),
        ("x-opencode-request", request_id.to_string()),
        ("x-opencode-client", "moyan-backend".to_string()),
    ])
}

fn build_chat_body(
    settings: &LlmSettingsStored,
    system: &str,
    user_content: serde_json::Value,
    max_tokens: Option<u32>,
) -> serde_json::Value {
    let mut body = json!({
        "model": settings.model,
        "temperature": settings.temperature,
        "response_format": { "type": "json_object" },
        "messages": [
            { "role": "system", "content": system },
            { "role": "user", "content": user_content }
        ]
    });
    if settings.model.to_ascii_lowercase().contains("deepseek") {
        // DeepSeek Flash defaults to thinking mode on the OpenCode gateway.
        // Coach and summary JSON already carry their own reasoning fields;
        // visible generation should stay in the normal content channel.
        body["reasoning_effort"] = json!("none");
    }
    if let Some(max_tokens) = max_tokens {
        body["max_tokens"] = json!(max_tokens);
    }
    body
}

async fn chat_completion(
    settings: &LlmSettingsStored,
    system: &str,
    user: &str,
    proxy: Option<&str>,
    max_tokens: Option<u32>,
) -> Result<String, AppError> {
    let base = settings.base_url.trim_end_matches('/');
    let url = format!("{base}/chat/completions");

    let body = build_chat_body(settings, system, json!(user), max_tokens);

    let mut builder = reqwest::Client::builder().timeout(std::time::Duration::from_secs(300));
    if let Some(proxy) = crate::domain::youtube_captions::normalize_proxy(proxy) {
        let proxy = reqwest::Proxy::all(&proxy)
            .map_err(|e| AppError::BadRequest(format!("Invalid proxy URL: {e}")))?;
        builder = builder.proxy(proxy);
    } else {
        // DeepSeek is reachable directly; bypass flaky system proxies.
        builder = builder.no_proxy();
    }

    let client = builder
        .build()
        .map_err(|e| AppError::Internal(format!("http client: {e}")))?;

    let session_id: String = uuid::Uuid::new_v4().simple().to_string();
    let request_id: String = uuid::Uuid::new_v4().simple().to_string();
    let mut request = client.post(&url).bearer_auth(settings.api_key.trim());
    for (name, value) in opencode_headers(&settings.base_url, &session_id, &request_id) {
        request = request.header(name, value);
    }
    let res = request
        .json(&body)
        .send()
        .await
        .map_err(|e| AppError::BadRequest(format!("LLM request failed: {e}")))?;

    let status = res.status();
    let raw_bytes = res
        .bytes()
        .await
        .map_err(|e| AppError::BadRequest(format!("LLM read body failed: {e}")))?;
    let raw = String::from_utf8_lossy(&raw_bytes).into_owned();

    if !status.is_success() {
        return Err(AppError::BadRequest(format!(
            "LLM error ({status}): {}",
            raw.chars().take(300).collect::<String>()
        )));
    }

    let parsed: ChatCompletionResponse = serde_json::from_str(&raw).map_err(|e| {
        AppError::BadRequest(format!(
            "LLM response parse failed: {e}; body={}",
            raw.chars().take(240).collect::<String>()
        ))
    })?;

    let content = parsed
        .choices
        .first()
        .and_then(|c| c.message.text())
        .unwrap_or_default();
    let content = content.trim();
    if content.is_empty() {
        return Err(AppError::BadRequest(format!(
            "LLM returned empty content; body={}",
            raw.chars().take(240).collect::<String>()
        )));
    }
    Ok(content.to_string())
}

/// Validate the admin-provided client before a request is sent. This keeps
/// unconfigured deployments from consuming quota for a call that cannot work.
pub fn ensure_configured(settings: &LlmSettingsStored) -> Result<(), AppError> {
    if settings.base_url.trim().is_empty()
        || settings.api_key.trim().is_empty()
        || settings.model.trim().is_empty()
    {
        return Err(AppError::ServiceUnavailable(
            "AI service is not configured".into(),
        ));
    }
    Ok(())
}

/// 供陪练等通用场景使用：走 OpenAI-compatible chat completions，要求 JSON 输出。
pub async fn chat_json(
    settings: &LlmSettingsStored,
    system: &str,
    user: &str,
    proxy: Option<&str>,
    max_tokens: Option<u32>,
) -> Result<String, AppError> {
    chat_completion(settings, system, user, proxy, max_tokens).await
}

fn stub_enabled() -> bool {
    matches!(
        std::env::var("MOYAN_COLLECT_STUB").as_deref(),
        Ok("1") | Ok("true") | Ok("TRUE")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_opencode_routing_headers_only_for_opencode() {
        let headers = opencode_headers("https://opencode.ai/zen/go/v1", "session-1", "request-1");
        assert_eq!(
            headers.get("x-opencode-session"),
            Some(&"session-1".to_string())
        );
        assert_eq!(
            headers.get("x-opencode-request"),
            Some(&"request-1".to_string())
        );
        assert_eq!(
            headers.get("x-opencode-client"),
            Some(&"moyan-backend".to_string())
        );
        assert!(
            opencode_headers("https://api.deepseek.com/v1", "session-1", "request-1").is_empty()
        );
    }

    #[test]
    fn rejects_unconfigured_llm_before_network_use() {
        assert!(ensure_configured(&LlmSettingsStored::default()).is_err());
        assert!(matches!(
            ensure_configured(&LlmSettingsStored {
                base_url: "https://api.example.com/v1".into(),
                api_key: "sk-test".into(),
                model: "model".into(),
                temperature: 0.3,
            }),
            Ok(())
        ));
    }

    #[test]
    fn disables_deepseek_thinking_in_chat_body() {
        let settings = LlmSettingsStored {
            base_url: "https://opencode.ai/zen/go/v1".into(),
            api_key: "sk-test".into(),
            model: "deepseek-flash".into(),
            temperature: 0.3,
        };
        let body = build_chat_body(&settings, "system", json!("hello"), Some(300));
        assert_eq!(body["reasoning_effort"], "none");
        assert_eq!(body["max_tokens"], 300);

        let gpt = LlmSettingsStored {
            model: "gpt-5.4".into(),
            ..settings
        };
        let body = build_chat_body(&gpt, "system", json!("hello"), None);
        assert!(body.get("reasoning_effort").is_none());
    }
}
