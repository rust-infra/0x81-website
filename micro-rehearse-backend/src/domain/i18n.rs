//! Locale negotiation and the localized error-message catalog.

use axum::http::HeaderMap;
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

    pub fn from_headers(headers: &HeaderMap) -> Self {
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
    Conflict,
    InvalidInput,
    TooManyRequests,
    InternalError,
    ServiceUnavailable,

    FieldRequired,
    FieldMustNotBeEmpty,
    FieldTooLong,
    FieldMaxItems,
    FieldOneOf,
    FieldBetween,
    TurnLimitReached,
    DialogueTooManyTurns,
    FocusPointsTooMany,
    HistoryTooManyTurns,
    HistoryAndUserTextTooLong,
    HistoryTooLong,
    UnsupportedLanguage,
    ChinesePromptNotReady,

    AiNotConfigured,
    CoachUnavailable,
    TranslateUnavailable,
    SummaryUnavailable,
    DraftUnavailable,
    ProfileUnavailable,
    SummaryInvalidJson,
    SummaryEmpty,
    DraftInvalidJson,

    ImageRequired,
    ImageTooMany,
    ImageMediaType,
    ImageInvalidBase64,
    ImageTooLarge,
    ImagesTotalTooLarge,

    ProfileKindInvalid,
    UploadedFileEmpty,
    UploadedFileTooLarge,
    UploadOnlyPdfDocx,
    InvalidDocxArchive,
    DocxMissingDocumentXml,
    DocxInvalidUtf8,
    DocxExpandsTooLarge,
    PdfExtractionFailed,
    OcrUnavailable,
    VisionNotSupported,
    OcrInvalidJson,
    OcrEmpty,
    ProfileInvalidJson,
    ProfileEmpty,

    SourceHashInvalid,
    InterpretRateLimited,
    PodcastRateLimited,
    QuotaExceeded,

    InvalidRequestBody,
    ThemeInvalid,
    SettingsLanguageInvalid,
    SpeechRequired,
    SpeechNotObject,
    SpeechProviderInvalid,
    SpeechSttProviderInvalid,
    SpeechSpeedOutOfRange,
    SpeechCredentialsForbidden,

    DigitalHumanUnavailable,
    DigitalHumanNotConfigured,
    InvalidClipRequest,
    ClipNotFound,
    ClipNotReady,
    PosterNotFound,
    ClipTextTooLong,
    ClipVoiceTooLong,

    MissingAuthorization,
    AuthServiceUrlMissing,
    AuthServiceUnavailable,
    InvalidToken,
    AuthInvalidJson,
    AccountInactive,
    InvalidMultipart,
    ReadUpload,
    DocsOrImagesRequired,
    MissingIdentity,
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
            Self::Conflict => ("conflict", "资源冲突"),
            Self::InvalidInput => ("invalid input", "输入无效"),
            Self::TooManyRequests => ("too many requests", "请求过于频繁"),
            Self::InternalError => ("Internal server error", "服务器内部错误"),
            Self::ServiceUnavailable => ("service unavailable", "服务暂不可用"),

            Self::FieldRequired => ("{field} is required", "{field} 为必填项"),
            Self::FieldMustNotBeEmpty => ("{field} must not be empty", "{field} 不能为空"),
            Self::FieldTooLong => (
                "{field} must be at most {max} characters",
                "{field} 不能超过 {max} 个字符",
            ),
            Self::FieldMaxItems => ("{field} must be at most {max}", "{field} 不能超过 {max} 项"),
            Self::FieldOneOf => (
                "{field} must be one of {allowed}",
                "{field} 必须是以下值之一：{allowed}",
            ),
            Self::FieldBetween => (
                "{field} must be between {min} and {max}",
                "{field} 必须在 {min} 到 {max} 之间",
            ),
            Self::TurnLimitReached => (
                "turn limit of {max_turns} has been reached",
                "已达到 {max_turns} 轮上限",
            ),
            Self::DialogueTooManyTurns => (
                "dialogue must have at most {max} turns",
                "dialogue 最多 {max} 轮",
            ),
            Self::FocusPointsTooMany => (
                "focus_points must have at most {max} items",
                "focus_points 最多 {max} 项",
            ),
            Self::HistoryTooManyTurns => (
                "history must have at most {max} turns",
                "history 最多 {max} 轮",
            ),
            Self::HistoryAndUserTextTooLong => (
                "history plus user_text must be at most {max} characters",
                "history 与 user_text 合计不能超过 {max} 个字符",
            ),
            Self::HistoryTooLong => ("history is too long", "history 过长"),
            Self::UnsupportedLanguage => (
                "unsupported language {language}",
                "不支持的语言：{language}",
            ),
            Self::ChinesePromptNotReady => (
                "Chinese practice is not available yet: the Chinese prompt template is scheduled for phase 7. You can switch the scenario language to en-* to continue for now.",
                "中文演练暂不可用：中文 prompt 模板属阶段 7（§4.4 决定先纯移植英文侧）。期间可以把场景的 language 改成 en-* 继续演练",
            ),

            Self::AiNotConfigured => ("AI service is not configured", "AI 服务尚未配置"),
            Self::CoachUnavailable => (
                "AI coach is temporarily unavailable",
                "AI 教练暂不可用，请稍后再试",
            ),
            Self::TranslateUnavailable => (
                "AI translator is temporarily unavailable",
                "AI 翻译暂不可用，请稍后再试",
            ),
            Self::SummaryUnavailable => (
                "AI coach summary is temporarily unavailable",
                "AI 复盘暂不可用，请稍后再试",
            ),
            Self::DraftUnavailable => (
                "AI scenario drafting is temporarily unavailable",
                "AI 场景生成暂不可用，请稍后再试",
            ),
            Self::ProfileUnavailable => (
                "AI profile extraction is temporarily unavailable",
                "AI 档案提取暂不可用，请稍后再试",
            ),
            Self::SummaryInvalidJson => {
                ("invalid summary JSON: {error}", "复盘 JSON 无效：{error}")
            }
            Self::SummaryEmpty => ("summary was empty", "复盘内容为空"),
            Self::DraftInvalidJson => (
                "invalid scenario draft JSON: {error}",
                "场景草稿 JSON 无效：{error}",
            ),

            Self::ImageRequired => ("at least one image is required", "至少需要一张图片"),
            Self::ImageTooMany => ("at most {max} images", "最多上传 {max} 张图片"),
            Self::ImageMediaType => (
                "media_type must be image/*",
                "media_type 必须以 image/ 开头",
            ),
            Self::ImageInvalidBase64 => (
                "image data is not valid base64",
                "图片数据不是有效的 base64",
            ),
            Self::ImageTooLarge => ("each image must be at most 1MB", "每张图片不能超过 1MB"),
            Self::ImagesTotalTooLarge => {
                ("images must total at most 4MB", "图片总大小不能超过 4MB")
            }

            Self::ProfileKindInvalid => (
                "kind must be resume or job",
                "kind 必须是 resume 或 job 之一",
            ),
            Self::UploadedFileEmpty => ("uploaded file is empty", "上传的文件为空"),
            Self::UploadedFileTooLarge => ("uploaded file is too large", "上传的文件过大"),
            Self::UploadOnlyPdfDocx => (
                "only .pdf and .docx are supported; use paste or photos otherwise",
                "仅支持 .pdf 和 .docx；其他格式请粘贴文本或拍照上传",
            ),
            Self::InvalidDocxArchive => ("invalid docx archive", "DOCX 压缩包无效"),
            Self::DocxMissingDocumentXml => (
                "docx is missing word/document.xml",
                "DOCX 缺少 word/document.xml",
            ),
            Self::DocxInvalidUtf8 => (
                "docx document.xml is not valid UTF-8",
                "DOCX 的 document.xml 不是有效的 UTF-8",
            ),
            Self::DocxExpandsTooLarge => (
                "docx document.xml expands beyond the upload limit",
                "DOCX 的 document.xml 解压后超过上传大小限制",
            ),
            Self::PdfExtractionFailed => ("pdf text extraction failed", "PDF 文本提取失败"),
            Self::OcrUnavailable => (
                "AI material parsing is temporarily unavailable",
                "AI 材料解析暂不可用，请稍后再试",
            ),
            Self::VisionNotSupported => (
                "The configured model does not accept image input. Use pasted text, or ask the admin to switch to a vision-capable model such as deepseek-flash.",
                "当前配置的模型不支持图片输入。请粘贴文本，或让管理员切换到支持视觉的模型（如 deepseek-flash）。",
            ),
            Self::OcrInvalidJson => ("invalid OCR JSON: {error}", "OCR JSON 无效：{error}"),
            Self::OcrEmpty => ("OCR returned no text", "OCR 未识别出文本"),
            Self::ProfileInvalidJson => {
                ("invalid profile JSON: {error}", "档案 JSON 无效：{error}")
            }
            Self::ProfileEmpty => ("profile was empty", "提取的档案内容为空"),

            Self::SourceHashInvalid => (
                "source_hash must be a sha256 hex digest",
                "source_hash 必须是 SHA-256 十六进制摘要",
            ),
            Self::InterpretRateLimited => (
                "Too many translation requests",
                "翻译请求过于频繁，请稍后再试",
            ),
            Self::PodcastRateLimited => (
                "Too many caption generation requests",
                "字幕生成请求过于频繁，请稍后再试",
            ),
            Self::QuotaExceeded => ("Daily coach quota exceeded", "今日职演配额已用完"),

            Self::InvalidRequestBody => ("invalid request body", "请求体无效"),
            Self::ThemeInvalid => (
                "theme must be one of light, dark",
                "theme 必须是 light 或 dark",
            ),
            Self::SettingsLanguageInvalid => (
                "language must be one of zh-CN, en",
                "language 必须是 zh-CN 或 en",
            ),
            Self::SpeechRequired => ("speech is required", "缺少 speech 配置"),
            Self::SpeechNotObject => ("speech must be a JSON object", "speech 必须是 JSON 对象"),
            Self::SpeechProviderInvalid => (
                "speech.provider must be one of webspeech, google, elevenlabs, aliyun",
                "speech.provider 必须是 webspeech、google、elevenlabs 或 aliyun",
            ),
            Self::SpeechSttProviderInvalid => (
                "speech.sttProvider must be one of system, google-cloud, gemini",
                "speech.sttProvider 必须是 system、google-cloud 或 gemini",
            ),
            Self::SpeechSpeedOutOfRange => (
                "speech.speech_speed must be between 0.1 and 2",
                "speech.speech_speed 必须在 0.1 到 2 之间",
            ),
            Self::SpeechCredentialsForbidden => (
                "speech must not contain credentials",
                "speech 中不能包含密钥等凭据",
            ),

            Self::DigitalHumanUnavailable => {
                ("Digital human service is unavailable", "数字人服务暂不可用")
            }
            Self::DigitalHumanNotConfigured => {
                ("Digital human is not configured", "数字人服务尚未配置")
            }
            Self::InvalidClipRequest => ("Invalid clip request", "数字人片段请求无效"),
            Self::ClipNotFound => ("Clip not found", "未找到数字人片段"),
            Self::ClipNotReady => ("Clip not ready", "数字人片段尚未就绪"),
            Self::PosterNotFound => ("Poster not found", "未找到数字人海报"),
            Self::ClipTextTooLong => ("text is too long", "text 过长"),
            Self::ClipVoiceTooLong => ("voice is too long", "voice 过长"),

            Self::MissingAuthorization => ("Missing authorization token", "缺少授权令牌"),
            Self::AuthServiceUrlMissing => (
                "AUTH_SERVICE_URL is not configured",
                "AUTH_SERVICE_URL 尚未配置",
            ),
            Self::AuthServiceUnavailable => ("Auth service is unavailable", "认证服务暂不可用"),
            Self::InvalidToken => ("Invalid or expired token", "令牌无效或已过期"),
            Self::AuthInvalidJson => (
                "Auth service returned invalid JSON",
                "认证服务返回了无效的 JSON",
            ),
            Self::AccountInactive => ("Account is inactive", "账号已停用"),
            Self::InvalidMultipart => ("invalid multipart: {error}", "multipart 请求无效：{error}"),
            Self::ReadUpload => ("read upload: {error}", "读取上传内容失败：{error}"),
            Self::DocsOrImagesRequired => (
                "docs or images is required",
                "请至少上传一个 docs 或 images",
            ),
            Self::MissingIdentity => ("missing X-User-Id", "缺少 X-User-Id 身份头"),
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

    pub fn too_long(field: impl Into<String>, max: usize) -> Self {
        Self::new(MessageKey::FieldTooLong)
            .arg("field", field.into())
            .arg("max", max)
    }

    pub fn max_items(field: impl Into<String>, max: usize) -> Self {
        Self::new(MessageKey::FieldMaxItems)
            .arg("field", field.into())
            .arg("max", max)
    }

    pub fn one_of(field: impl Into<String>, allowed: &[&str]) -> Self {
        Self::new(MessageKey::FieldOneOf)
            .arg("field", field.into())
            .arg("allowed", allowed.join(", "))
    }

    pub fn between(field: impl Into<String>, min: impl ToString, max: impl ToString) -> Self {
        Self::new(MessageKey::FieldBetween)
            .arg("field", field.into())
            .arg("min", min)
            .arg("max", max)
    }

    pub fn unsupported_language(language: &str) -> Self {
        Self::new(MessageKey::UnsupportedLanguage).arg("language", format!("{language:?}"))
    }
}

impl From<MessageKey> for Message {
    fn from(key: MessageKey) -> Self {
        Self::new(key)
    }
}

tokio::task_local! {
    static HTTP_LOCALE: Locale;
}

pub async fn with_locale<F: std::future::Future>(locale: Locale, future: F) -> F::Output {
    HTTP_LOCALE.scope(locale, future).await
}

pub fn current_locale() -> Locale {
    HTTP_LOCALE.try_with(|locale| *locale).unwrap_or(Locale::En)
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
        assert_eq!(Locale::from_accept_language(Some("zh")), Locale::ZhCn);
        assert_eq!(Locale::from_accept_language(Some("fr-FR")), Locale::En);
        assert_eq!(Locale::from_accept_language(None), Locale::En);
    }

    #[test]
    fn renders_parameters_per_locale() {
        let message = Message::too_long("turns[0].text", 1200);
        assert_eq!(
            message.render(Locale::En),
            "turns[0].text must be at most 1200 characters"
        );
        assert_eq!(
            message.render(Locale::ZhCn),
            "turns[0].text 不能超过 1200 个字符"
        );
    }
}
