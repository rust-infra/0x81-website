//! User settings document validation and timestamps.

use chrono::{SecondsFormat, Utc};
use serde_json::{Map, Value};

use super::{
    AppError,
    i18n::{Message, MessageKey},
};

const VALID_THEMES: &[&str] = &["light", "dark"];
const VALID_UI_LANGUAGES: &[&str] = &["zh-CN", "en"];
const VALID_TTS_PROVIDERS: &[&str] = &["webspeech", "google", "elevenlabs", "aliyun"];
const VALID_STT_PROVIDERS: &[&str] = &["system", "google-cloud", "gemini"];
const SECRET_SPEECH_KEYS: &[&str] = &[
    "googleKey",
    "elevenLabsKey",
    "aliyunKey",
    "googleCloudServiceAccountJson",
    "geminiApiKey",
];

pub fn validate_and_stamp(raw: &str) -> Result<String, AppError> {
    let mut doc: Map<String, Value> = serde_json::from_str(raw)
        .map_err(|_| AppError::bad_request(MessageKey::InvalidRequestBody))?;
    let theme = doc
        .get("theme")
        .and_then(Value::as_str)
        .ok_or_else(|| AppError::bad_request(MessageKey::ThemeInvalid))?;
    if !VALID_THEMES.contains(&theme) {
        return Err(AppError::bad_request(MessageKey::ThemeInvalid));
    }
    let language = doc
        .get("language")
        .and_then(Value::as_str)
        .ok_or_else(|| AppError::bad_request(MessageKey::SettingsLanguageInvalid))?;
    if !VALID_UI_LANGUAGES.contains(&language) {
        return Err(AppError::bad_request(MessageKey::SettingsLanguageInvalid));
    }
    let speech = doc
        .get("speech")
        .ok_or_else(|| AppError::bad_request(MessageKey::SpeechRequired))?;
    let speech = speech
        .as_object()
        .ok_or_else(|| AppError::bad_request(MessageKey::SpeechNotObject))?;
    if let Some(provider) = speech.get("provider").and_then(Value::as_str)
        && !provider.is_empty()
        && !VALID_TTS_PROVIDERS.contains(&provider)
    {
        return Err(AppError::bad_request(MessageKey::SpeechProviderInvalid));
    }
    if let Some(provider) = speech.get("sttProvider").and_then(Value::as_str)
        && !provider.is_empty()
        && !VALID_STT_PROVIDERS.contains(&provider)
    {
        return Err(AppError::bad_request(MessageKey::SpeechSttProviderInvalid));
    }
    if let Some(speed) = speech.get("speech_speed").and_then(Value::as_f64)
        && !(0.1..=2.0).contains(&speed)
    {
        return Err(AppError::bad_request(Message::between(
            "speech.speech_speed",
            0.1,
            2,
        )));
    }
    if SECRET_SPEECH_KEYS
        .iter()
        .any(|key| speech.contains_key(*key))
    {
        return Err(AppError::bad_request(
            MessageKey::SpeechCredentialsForbidden,
        ));
    }
    let timestamp = Utc::now().to_rfc3339_opts(SecondsFormat::Micros, true);
    doc.insert("updated_at".to_owned(), Value::String(timestamp));
    serde_json::to_string(&Value::Object(doc))
        .map_err(|error| AppError::internal(format!("marshal user settings: {error}")))
}
