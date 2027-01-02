//! Material document parsing, OCR, and profile extraction.

use std::{
    io::{Cursor, Read},
    sync::Arc,
};

use serde::Deserialize;

use crate::llm::{Client, ImagePart, LlmError, validate_images, vision_unsupported_hint};

use super::{
    AppError,
    guards::{count_chars, strip_code_fences},
    i18n::{Message, MessageKey},
    model::{
        MATERIAL_PROFILE_KINDS, MaterialProfileRequest, MaterialProfileResponse,
        MaterialTextResponse,
    },
    quota::QuotaService,
    settings::LlmSettingsService,
};

const MAX_TEXT_CHARS: usize = 20_000;
const MAX_PROFILE_TOKENS: u32 = 1_600;
pub const MAX_UPLOAD_BYTES: usize = 10 * 1024 * 1024;
const SCANNED_TEXT_THRESHOLD: usize = 200;
const MAX_OCR_TOKENS: u32 = 4_000;

const RESUME_PROMPT: &str = r#"You extract hiring-focused profiles from resumes. Return JSON only: {"profile":"..."}
Cover: years and domain, core tech stack, 2-3 notable projects with concrete outcomes, and 3 likely interview follow-up angles. Under 800 characters, Simplified Chinese. Never invent facts that are not in the text."#;

const JOB_PROMPT: &str = r#"You extract hiring-focused profiles from job postings. Return JSON only: {"profile":"..."}
Cover: role and seniority, must-have skills, nice-to-have skills, and the 3 capabilities the interview will most likely probe. Under 600 characters, Simplified Chinese. Never invent requirements that are not in the text."#;

const OCR_SYSTEM_PROMPT: &str = r#"You transcribe documents verbatim. Return JSON only: {"text":"..."}
Transcribe every visible character exactly as it appears, including headings, dates, numbers and contact details. Do NOT summarise, translate, rewrite, reorder or fill in gaps. Preserve line breaks between logical blocks. If a region is unreadable, write [unclear] in place."#;

pub struct MaterialService {
    quota: Arc<QuotaService>,
    settings: Arc<LlmSettingsService>,
    client: Client,
}

impl MaterialService {
    pub fn new(
        quota: Arc<QuotaService>,
        settings: Arc<LlmSettingsService>,
        client: Client,
    ) -> Self {
        Self {
            quota,
            settings,
            client,
        }
    }

    pub async fn profile(
        &self,
        user_id: &str,
        request: MaterialProfileRequest,
    ) -> Result<MaterialProfileResponse, AppError> {
        if !MATERIAL_PROFILE_KINDS.contains(&request.kind.as_str()) {
            return Err(AppError::bad_request(MessageKey::ProfileKindInvalid));
        }
        if request.text.trim().is_empty() {
            return Err(AppError::bad_request(Message::required("text")));
        }
        if count_chars(&request.text) > MAX_TEXT_CHARS {
            return Err(AppError::bad_request(Message::too_long(
                "text",
                MAX_TEXT_CHARS,
            )));
        }
        let settings = self.settings.resolve().await?;
        if !settings.configured() {
            return Err(AppError::unavailable(MessageKey::AiNotConfigured));
        }
        self.quota.check_and_consume(user_id).await?;
        let system = if request.kind == "job" {
            JOB_PROMPT
        } else {
            RESUME_PROMPT
        };
        let raw = self
            .client
            .chat_json(&settings, system, request.text.trim(), MAX_PROFILE_TOKENS)
            .await
            .map_err(|_| AppError::unavailable(MessageKey::ProfileUnavailable))?;
        let profile = parse_profile_payload(&raw)?;
        Ok(MaterialProfileResponse {
            kind: request.kind,
            profile,
        })
    }

    pub async fn ocr(&self, user_id: &str, images: &[ImagePart]) -> Result<String, AppError> {
        validate_images(images).map_err(AppError::bad_request)?;
        let settings = self.settings.resolve().await?;
        if !settings.configured() {
            return Err(AppError::unavailable(MessageKey::AiNotConfigured));
        }
        self.quota.check_and_consume(user_id).await?;
        let raw = self
            .client
            .chat_json_with_images(
                &settings,
                OCR_SYSTEM_PROMPT,
                "Transcribe the attached document images.",
                images,
                MAX_OCR_TOKENS,
            )
            .await
            .map_err(map_ocr_upstream_error)?;
        parse_ocr_payload(&raw)
    }

    pub async fn ocr_text_response(
        &self,
        user_id: &str,
        images: &[ImagePart],
    ) -> Result<MaterialTextResponse, AppError> {
        let text = self.ocr(user_id, images).await?;
        Ok(MaterialTextResponse {
            char_count: count_chars(&text),
            text,
            likely_scanned: false,
            source: "image".to_owned(),
        })
    }

    pub fn document_text_response(
        file_name: &str,
        data: &[u8],
    ) -> Result<MaterialTextResponse, AppError> {
        let parsed = parse_document(file_name, data)?;
        Ok(MaterialTextResponse {
            text: parsed.text,
            char_count: parsed.char_count,
            likely_scanned: parsed.likely_scanned,
            source: "document".to_owned(),
        })
    }
}

#[derive(Debug, Clone)]
pub struct ParsedDocument {
    pub text: String,
    pub char_count: usize,
    pub likely_scanned: bool,
}

pub fn is_likely_scanned(text: &str) -> bool {
    count_chars(text) < SCANNED_TEXT_THRESHOLD
}

pub fn parse_document(file_name: &str, data: &[u8]) -> Result<ParsedDocument, AppError> {
    if data.is_empty() {
        return Err(AppError::bad_request(MessageKey::UploadedFileEmpty));
    }
    if data.len() > MAX_UPLOAD_BYTES {
        return Err(AppError::bad_request(MessageKey::UploadedFileTooLarge));
    }
    let lower = file_name.to_ascii_lowercase();
    let text = if lower.ends_with(".pdf") {
        parse_pdf(data)?
    } else if lower.ends_with(".docx") {
        parse_docx(data)?
    } else {
        return Err(AppError::bad_request(MessageKey::UploadOnlyPdfDocx));
    };
    Ok(ParsedDocument {
        char_count: count_chars(&text),
        likely_scanned: is_likely_scanned(&text),
        text,
    })
}

fn parse_docx(data: &[u8]) -> Result<String, AppError> {
    let cursor = Cursor::new(data);
    let mut archive = zip::ZipArchive::new(cursor)
        .map_err(|_| AppError::bad_request(MessageKey::InvalidDocxArchive))?;
    let mut entry = archive
        .by_name("word/document.xml")
        .map_err(|_| AppError::bad_request(MessageKey::DocxMissingDocumentXml))?;
    let mut raw = Vec::new();
    entry
        .by_ref()
        .take((MAX_UPLOAD_BYTES + 1) as u64)
        .read_to_end(&mut raw)
        .map_err(|_| AppError::bad_request(MessageKey::DocxInvalidUtf8))?;
    let xml =
        String::from_utf8(raw).map_err(|_| AppError::bad_request(MessageKey::DocxInvalidUtf8))?;
    if xml.len() > MAX_UPLOAD_BYTES {
        return Err(AppError::bad_request(MessageKey::DocxExpandsTooLarge));
    }
    Ok(docx_xml_to_text(&xml))
}

fn parse_pdf(data: &[u8]) -> Result<String, AppError> {
    let text = pdf_extract::extract_text_from_mem(data)
        .map_err(|_| AppError::bad_request(MessageKey::PdfExtractionFailed))?;
    Ok(normalize_lines(&text))
}

pub fn docx_xml_to_text(xml: &str) -> String {
    let with_breaks = xml
        .replace("</w:p>", "\n")
        .replace("<w:br/>", "\n")
        .replace("<w:tab/>", "\t");
    let mut text = String::with_capacity(with_breaks.len());
    let mut in_tag = false;
    for ch in with_breaks.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => text.push(ch),
            _ => {}
        }
    }
    let decoded = text
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'");
    normalize_lines(&decoded)
}

fn normalize_lines(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn map_ocr_upstream_error(error: LlmError) -> AppError {
    if let LlmError::Upstream { status, detail } = &error {
        let message = format!("LLM error ({status}): {detail}");
        if vision_unsupported_hint(&message) {
            return AppError::new(
                super::ErrorCode::InvalidInput,
                MessageKey::VisionNotSupported,
            )
            .with_field("reason", "vision_not_supported");
        }
    }
    AppError::unavailable(MessageKey::OcrUnavailable)
}

#[derive(Debug, Deserialize, Default)]
struct OcrPayload {
    #[serde(default)]
    text: String,
}

fn parse_ocr_payload(raw: &str) -> Result<String, AppError> {
    let payload: OcrPayload = serde_json::from_str(&strip_code_fences(raw)).map_err(|error| {
        AppError::bad_request(Message::new(MessageKey::OcrInvalidJson).arg("error", error))
    })?;
    let text = payload.text.trim();
    if text.is_empty() {
        return Err(AppError::bad_request(MessageKey::OcrEmpty));
    }
    Ok(text.to_owned())
}

#[derive(Debug, Deserialize, Default)]
struct ProfilePayload {
    #[serde(default)]
    profile: String,
}

fn parse_profile_payload(raw: &str) -> Result<String, AppError> {
    let payload: ProfilePayload =
        serde_json::from_str(&strip_code_fences(raw)).map_err(|error| {
            AppError::bad_request(Message::new(MessageKey::ProfileInvalidJson).arg("error", error))
        })?;
    let profile = payload.profile.trim();
    if profile.is_empty() {
        return Err(AppError::bad_request(MessageKey::ProfileEmpty));
    }
    Ok(profile.to_owned())
}
