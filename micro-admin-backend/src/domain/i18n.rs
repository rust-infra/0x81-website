//! Locale negotiation and the localized admin error-message catalog.

use rust_micro::Context;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Locale {
    #[default]
    En,
    ZhCn,
}

impl Locale {
    pub fn from_accept_language(raw: Option<&str>) -> Self {
        raw.and_then(match_accept_language).unwrap_or(Self::En)
    }

    pub fn from_headers(headers: &axum::http::HeaderMap) -> Self {
        headers
            .get_all("accept-language")
            .iter()
            .filter_map(|value| value.to_str().ok())
            .find_map(match_accept_language)
            .unwrap_or(Self::En)
    }

    pub fn from_ctx(ctx: &Context) -> Self {
        Self::from_accept_language(ctx.value("Accept-Language"))
    }

    pub fn text(self, key: MessageKey) -> String {
        Message::new(key).render(self)
    }
}

fn match_accept_language(raw: &str) -> Option<Locale> {
    for part in raw.split(',') {
        let tag = part
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        if tag == "zh" || tag.starts_with("zh-") {
            return Some(Locale::ZhCn);
        }
        if tag == "en" || tag.starts_with("en-") {
            return Some(Locale::En);
        }
    }
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageKey {
    BadRequest,
    Unauthorized,
    NotFound,
    InvalidInput,
    InternalError,
    ServiceUnavailable,

    FieldRequired,
    FieldMustNotBeEmpty,
    FieldTooLong,
    FieldOneOf,
    InvalidStatus,
    InvalidRole,
    InvalidImportMode,
    ImportValidationFailed,

    DeckNotFound,
    CardNotFound,
    UserNotFound,
    ConfigNotFound,
    CollectJobNotFound,
    CaptionsNotAvailable,
    CaptionsEmpty,
    VideoIdRequired,
    NoCardsToImport,
    InvalidCollectStatus,
    CannotPauseJob,
    InvalidMultipart,
    MissingUploadFile,
    InvalidXlsx,
    MissingSheet,
    MissingColumn,
    SheetMissingHeader,
    UnsupportedSttProvider,
    UnsupportedTtsProvider,
    ConfigValueTooLarge,
    ConfigKeyInvalid,
    InvalidYoutubeUrl,
    YoutubeUrlRequired,
    YoutubeNoCaptions,
    YoutubeNoEnglishCaptions,
    YoutubeToolTimedOut,
    YoutubeToolFailed,
    YoutubeNoAudio,
    LlmNotConfigured,
    LlmRequestFailed,
    LlmInvalidResponse,
    LlmEmptyCards,
    HostedFileNotFound,
    AdminTokenMissing,
    AdminTokenInvalid,
    AdminTokenNotConfigured,
    InvalidJobSnapshot,
    UnsupportedExportFormat,
}

impl MessageKey {
    pub const fn template(self, locale: Locale) -> &'static str {
        let (en, zh) = self.templates();
        match locale {
            Locale::En => en,
            Locale::ZhCn => zh,
        }
    }

    const fn templates(self) -> (&'static str, &'static str) {
        match self {
            Self::BadRequest => ("bad request", "请求无效"),
            Self::Unauthorized => ("unauthorized", "未授权"),
            Self::NotFound => ("not found", "资源不存在"),
            Self::InvalidInput => ("invalid input", "输入无效"),
            Self::InternalError => ("Internal server error", "服务器内部错误"),
            Self::ServiceUnavailable => ("service unavailable", "服务暂不可用"),

            Self::FieldRequired => ("{field} is required", "{field} 为必填项"),
            Self::FieldMustNotBeEmpty => ("{field} must not be empty", "{field} 不能为空"),
            Self::FieldTooLong => (
                "{field} must be at most {max} characters",
                "{field} 不能超过 {max} 个字符",
            ),
            Self::FieldOneOf => (
                "{field} must be one of {allowed}",
                "{field} 必须是以下值之一：{allowed}",
            ),
            Self::InvalidStatus => ("invalid status: {value}", "无效的状态：{value}"),
            Self::InvalidRole => ("invalid role: {value}", "无效的角色：{value}"),
            Self::InvalidImportMode => ("invalid import mode: {value}", "无效的导入模式：{value}"),
            Self::ImportValidationFailed => ("import validation failed", "导入校验失败"),

            Self::DeckNotFound => ("deck not found", "词库不存在"),
            Self::CardNotFound => ("card not found", "卡片不存在"),
            Self::UserNotFound => ("user not found", "用户不存在"),
            Self::ConfigNotFound => ("config not found: {key}", "配置不存在：{key}"),
            Self::CollectJobNotFound => ("collect job not found", "采集任务不存在"),
            Self::CaptionsNotAvailable => (
                "captions are not available for this job yet",
                "该任务的字幕尚未生成",
            ),
            Self::CaptionsEmpty => ("captions are empty", "字幕内容为空"),
            Self::VideoIdRequired => (
                "collect job has no video id yet; wait until captions were fetched",
                "采集任务还没有视频 ID，请等待字幕抓取完成",
            ),
            Self::NoCardsToImport => ("no cards to import", "没有可导入的卡片"),
            Self::InvalidCollectStatus => (
                "invalid collect job status: {value}",
                "无效的采集任务状态：{value}",
            ),
            Self::CannotPauseJob => (
                "cannot pause job in status {status}",
                "任务处于 {status} 状态，无法暂停",
            ),
            Self::InvalidMultipart => ("invalid multipart upload", "上传表单无效"),
            Self::MissingUploadFile => ("missing upload field 'file'", "缺少上传字段 file"),
            Self::InvalidXlsx => ("invalid xlsx file: {detail}", "xlsx 文件无效：{detail}"),
            Self::MissingSheet => ("missing worksheet: {sheet}", "缺少工作表：{sheet}"),
            Self::MissingColumn => (
                "sheet '{sheet}' is missing required column '{column}'",
                "工作表 {sheet} 缺少必填列 {column}",
            ),
            Self::SheetMissingHeader => (
                "sheet '{sheet}' is missing a header row",
                "工作表 {sheet} 缺少标题行",
            ),
            Self::UnsupportedSttProvider => (
                "unsupported STT provider: {provider}",
                "不支持的语音识别服务商：{provider}",
            ),
            Self::UnsupportedTtsProvider => (
                "unsupported TTS provider: {provider}",
                "不支持的语音合成服务商：{provider}",
            ),
            Self::ConfigValueTooLarge => (
                "config value is too large (max {max} bytes)",
                "配置值过大（上限 {max} 字节）",
            ),
            Self::ConfigKeyInvalid => (
                "config key may only contain letters, numbers, '.', '_', '-' and ':'",
                "配置键只能包含字母、数字、'.'、'_'、'-' 和 ':'",
            ),
            Self::InvalidYoutubeUrl => ("invalid YouTube URL", "YouTube 链接无效"),
            Self::YoutubeUrlRequired => ("YouTube URL is required", "YouTube 链接为必填项"),
            Self::YoutubeNoCaptions => {
                ("video has no usable captions/subtitles", "视频没有可用字幕")
            }
            Self::YoutubeNoEnglishCaptions => (
                "no English captions found for this video",
                "未找到该视频的英文字幕",
            ),
            Self::YoutubeToolTimedOut => (
                "yt-dlp timed out: {operation}",
                "yt-dlp 执行超时：{operation}",
            ),
            Self::YoutubeToolFailed => {
                ("yt-dlp failed: {operation}", "yt-dlp 执行失败：{operation}")
            }
            Self::YoutubeNoAudio => ("yt-dlp produced no audio file", "yt-dlp 未生成音频文件"),
            Self::LlmNotConfigured => ("AI service is not configured", "AI 服务尚未配置"),
            Self::LlmRequestFailed => ("AI request failed: {detail}", "AI 请求失败：{detail}"),
            Self::LlmInvalidResponse => ("invalid AI response: {detail}", "AI 响应无效：{detail}"),
            Self::LlmEmptyCards => ("AI returned no cards: {detail}", "AI 未返回卡片：{detail}"),
            Self::HostedFileNotFound => ("file not found", "文件不存在"),
            Self::AdminTokenMissing => ("admin token is missing", "缺少管理员令牌"),
            Self::AdminTokenInvalid => ("invalid admin token", "管理员令牌无效"),
            Self::AdminTokenNotConfigured => ("admin token is not configured", "未配置管理员令牌"),
            Self::InvalidJobSnapshot => ("invalid collect job snapshot", "采集任务数据无效"),
            Self::UnsupportedExportFormat => (
                "unsupported export format: {format}",
                "不支持的导出格式：{format}",
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    key: MessageKey,
    args: Vec<(&'static str, String)>,
}

impl Message {
    pub fn new(key: MessageKey) -> Self {
        Self {
            key,
            args: Vec::new(),
        }
    }

    pub fn arg(mut self, name: &'static str, value: impl ToString) -> Self {
        self.args.push((name, value.to_string()));
        self
    }

    pub fn render(&self, locale: Locale) -> String {
        let mut rendered = self.key.template(locale).to_owned();
        for (name, value) in &self.args {
            rendered = rendered.replace(&format!("{{{name}}}"), value);
        }
        rendered
    }

    pub fn key(&self) -> MessageKey {
        self.key
    }

    pub fn required(field: impl Into<String>) -> Self {
        Self::new(MessageKey::FieldRequired).arg("field", field.into())
    }

    pub fn must_not_be_empty(field: impl Into<String>) -> Self {
        Self::new(MessageKey::FieldMustNotBeEmpty).arg("field", field.into())
    }
}

impl From<MessageKey> for Message {
    fn from(key: MessageKey) -> Self {
        Self::new(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negotiates_supported_language_and_falls_back_to_english() {
        assert_eq!(
            Locale::from_accept_language(Some("zh-CN,zh;q=0.9,en;q=0.8")),
            Locale::ZhCn
        );
        assert_eq!(Locale::from_accept_language(Some("en-US")), Locale::En);
        assert_eq!(Locale::from_accept_language(Some("fr-FR")), Locale::En);
        assert_eq!(Locale::from_accept_language(None), Locale::En);
    }

    #[test]
    fn renders_parameters_per_locale() {
        let message = Message::new(MessageKey::ConfigNotFound).arg("key", "feature.rollout");
        assert_eq!(
            message.render(Locale::En),
            "config not found: feature.rollout"
        );
        assert_eq!(message.render(Locale::ZhCn), "配置不存在：feature.rollout");
    }
}
