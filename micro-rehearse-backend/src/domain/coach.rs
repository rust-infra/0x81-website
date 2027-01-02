//! Coach orchestration: turn, summary, translate, and scenario draft.

use std::{sync::Arc, time::Duration};

use serde::Deserialize;
use uuid::Uuid;

use crate::{llm::Client, scenarios::Catalog};

use super::{
    AppError,
    guards::{
        MAX_DIALOGUE_TURN_CHARS, MAX_TURN_TOKENS, build_transcript, check_len, count_chars,
        degraded_response, mood_valid, next_turn_index, resolve_language, resolve_mode,
        sanitize_next_lines, strip_code_fences, trim_reply, validate_history,
        validate_language_ready, validate_material, validate_scenario, validate_summary_history,
    },
    i18n::{Message, MessageKey},
    limiter::RateLimiter,
    model::{
        ALL_LANGUAGES, Expression, Feedback, InterviewFeedback, Scenario, ScenarioDraftRequest,
        SummaryRequest, SummaryResponse, SummaryStats, TranslateRequest, TranslateResponse,
        TurnRequest, TurnResponse,
    },
    prompts::{DRAFT_SYSTEM_PROMPT, build_summary_system_prompt, build_system_prompt},
    quota::{QuotaService, QuotaSnapshot},
    settings::LlmSettingsService,
};

const TRANSLATE_MAX_CHARS: usize = 1_200;
const TRANSLATE_MAX_TOKENS: u32 = 800;
const TRANSLATE_TIMEOUT: Duration = Duration::from_secs(20);
const INTERPRET_PER_MINUTE: u32 = 60;
const MAX_SUMMARY_TOKENS: u32 = 3_000;
const MAX_SUMMARY_ITEMS: usize = 3;
const MAX_DRAFT_DESCRIPTION_CHARS: usize = 200;
const MAX_DRAFT_TOKENS: u32 = 1_100;
const MAX_OPENING_SUGGESTION_CHARS: usize = 160;
const MAX_OPENING_SUGGESTIONS: usize = 2;

const TRANSLATE_SYSTEM_PROMPT: &str = r#"You are a professional simultaneous interpreter working for a Chinese foreign-trade team.
Translate the user's English utterance into Simplified Chinese.

Rules:
- Output JSON only, no markdown fences, matching exactly this shape: {"translation":"..."}
- Translate meaning, not words. The result must read like natural spoken Chinese.
- Keep every number, price, quantity, date, unit and Incoterm exactly as spoken
  (e.g. 3.50 USD, MOQ 5,000 pcs, FOB Shanghai, CIF, 45 days). Never round or reinterpret them.
- Preserve product models, company names and technical terms; do not invent equivalents.
- If the utterance is incomplete or unclear, translate the part that is clear and keep it short.
- Do not add explanations, notes or punctuation beyond the translation itself."#;

pub struct CoachService {
    quota: Arc<QuotaService>,
    settings: Arc<LlmSettingsService>,
    catalog: Arc<Catalog>,
    client: Client,
    interpret_limiter: RateLimiter,
}

impl CoachService {
    pub fn new(
        quota: Arc<QuotaService>,
        settings: Arc<LlmSettingsService>,
        catalog: Arc<Catalog>,
        client: Client,
    ) -> Self {
        Self {
            quota,
            settings,
            catalog,
            client,
            interpret_limiter: RateLimiter::default(),
        }
    }

    pub async fn quota_view(&self, user_id: &str) -> Result<(QuotaSnapshot, bool), AppError> {
        let snapshot = self.quota.snapshot(user_id).await?;
        let settings = self.settings.resolve().await?;
        Ok((snapshot, settings.configured()))
    }

    pub async fn turn(
        &self,
        user_id: &str,
        request: TurnRequest,
    ) -> Result<TurnResponse, AppError> {
        let scenario = validate_scenario(request.scenario).map_err(AppError::bad_request)?;
        let scripted_reply = match request.scripted_reply.as_deref() {
            Some(raw) => {
                let trimmed = raw.trim();
                if trimmed.is_empty() {
                    return Err(AppError::bad_request(Message::must_not_be_empty(
                        "scripted_reply",
                    )));
                }
                check_len("scripted_reply", trimmed, MAX_DIALOGUE_TURN_CHARS)
                    .map_err(AppError::bad_request)?;
                Some(trimmed.to_owned())
            }
            None => None,
        };
        validate_history(&request.history, &request.user_text).map_err(AppError::bad_request)?;
        let turn_index = next_turn_index(
            &request.history,
            request.completed_turns,
            scenario.max_turns,
        )
        .map_err(AppError::bad_request)?;
        if let Some(material) = &request.material {
            validate_material(material).map_err(AppError::bad_request)?;
        }
        let mode = resolve_mode(&request.mode).map_err(AppError::bad_request)?;
        let language = resolve_language(&scenario, request.language.as_deref())
            .map_err(AppError::bad_request)?;
        validate_language_ready(&language).map_err(AppError::bad_request)?;

        let settings = self.settings.resolve().await?;
        if !settings.configured() {
            return Err(AppError::unavailable(MessageKey::AiNotConfigured));
        }
        self.quota.check_and_consume(user_id).await?;

        let guidance = self.guidance(request.scenario_id.as_deref(), &scenario);
        let mut system = build_system_prompt(
            &scenario,
            guidance.as_deref(),
            request.material.as_ref(),
            &language,
        )
        .map_err(AppError::bad_request)?;
        if let Some(scripted_reply) = &scripted_reply {
            system.push_str("\n\nSCRIPTED COACH REPLY (fixed, must be used verbatim):\n");
            system.push_str(&escape_prompt_delimiters(scripted_reply));
            system.push_str(
                "\nFor this turn, \"reply\" must be exactly this fixed line. \"reply_translation\" must be its natural Simplified Chinese translation. Still evaluate the learner's latest message and return feedback, better_phrasing, expressions, and next_lines. Do not invent a different coach line.",
            );
        }
        let transcript = build_transcript(&request.history, &request.user_text);
        let mut raw = self
            .client
            .chat_json(&settings, &system, &transcript, MAX_TURN_TOKENS as u32)
            .await;
        if raw.is_err() {
            raw = self
                .client
                .chat_json(&settings, &system, &transcript, MAX_TURN_TOKENS as u32)
                .await;
        }
        let limit_reached = turn_index >= scenario.max_turns;
        let raw = match raw {
            Ok(raw) => raw,
            Err(_) => return Err(AppError::unavailable(MessageKey::CoachUnavailable)),
        };
        let mut parsed = match parse_turn_payload(&raw) {
            Ok(parsed) => parsed,
            Err(_) => {
                let mut degraded = degraded_response(&raw, turn_index, limit_reached);
                if scripted_reply.is_some() {
                    degraded.reply = scripted_reply.clone().unwrap_or_default();
                    degraded.reply_translation = None;
                }
                return Ok(degraded);
            }
        };
        if mode == "immersion" {
            parsed.feedback = None;
        }
        parsed.next_lines =
            sanitize_next_lines(&parsed.next_lines, parsed.feedback.as_ref(), &parsed.reply);
        if let Some(scripted_reply) = scripted_reply {
            if parsed.reply.trim() != scripted_reply {
                parsed.reply_translation = None;
            }
            parsed.reply = scripted_reply;
            parsed.next_lines.clear();
        }
        parsed.turn_index = turn_index;
        parsed.limit_reached = limit_reached;
        Ok(parsed)
    }

    pub async fn summary(&self, request: SummaryRequest) -> Result<SummaryResponse, AppError> {
        let scenario = validate_scenario(request.scenario).map_err(AppError::bad_request)?;
        validate_summary_history(&request.history).map_err(AppError::bad_request)?;
        if let Some(material) = &request.material {
            validate_material(material).map_err(AppError::bad_request)?;
        }
        let language = summary_language(&scenario, request.language.as_deref());
        validate_language_ready(&language).map_err(AppError::bad_request)?;
        let settings = self.settings.resolve().await?;
        if !settings.configured() {
            return Err(AppError::unavailable(MessageKey::AiNotConfigured));
        }
        let system = build_summary_system_prompt(&scenario, request.material.as_ref(), &language)
            .map_err(AppError::bad_request)?;
        let guidance = self
            .guidance(request.scenario_id.as_deref(), &scenario)
            .unwrap_or_else(|| "none".to_owned());
        let transcript = format!(
            "{}\n\nAdditional teaching guidance: {}\nWrite strengths/improvements/expressions in {}.",
            build_transcript(&request.history, "(end of session)"),
            guidance,
            summary_target_language(request.language.as_deref()),
        );
        let raw = self
            .client
            .chat_json(&settings, &system, &transcript, MAX_SUMMARY_TOKENS)
            .await
            .map_err(|_| AppError::unavailable(MessageKey::SummaryUnavailable))?;
        parse_summary_payload(&raw, summary_stats(&request.history))
    }

    pub async fn translate(
        &self,
        user_id: &str,
        request: TranslateRequest,
    ) -> Result<TranslateResponse, AppError> {
        let text = request.text.trim();
        if text.is_empty() {
            return Err(AppError::bad_request(Message::must_not_be_empty("text")));
        }
        if count_chars(text) > TRANSLATE_MAX_CHARS {
            return Err(AppError::bad_request(Message::too_long(
                "text",
                TRANSLATE_MAX_CHARS,
            )));
        }
        let settings = self.settings.resolve().await?;
        if !settings.configured() {
            return Err(AppError::unavailable(MessageKey::AiNotConfigured));
        }
        if !self.interpret_limiter.allow(user_id, INTERPRET_PER_MINUTE) {
            return Err(AppError::too_many_requests(
                MessageKey::InterpretRateLimited,
                "interpret_rate_limited",
                Vec::<(String, String)>::new(),
            ));
        }
        let raw = tokio::time::timeout(
            TRANSLATE_TIMEOUT,
            self.client.chat_json(
                &settings,
                TRANSLATE_SYSTEM_PROMPT,
                text,
                TRANSLATE_MAX_TOKENS,
            ),
        )
        .await
        .map_err(|_| AppError::unavailable(MessageKey::TranslateUnavailable))?
        .map_err(|_| AppError::unavailable(MessageKey::TranslateUnavailable))?;
        let translation = parse_translation(&raw)
            .map_err(|_| AppError::unavailable(MessageKey::TranslateUnavailable))?;
        Ok(TranslateResponse { translation })
    }

    pub async fn draft_scenario(
        &self,
        user_id: &str,
        request: ScenarioDraftRequest,
    ) -> Result<Scenario, AppError> {
        let description = request.description.trim();
        if description.is_empty() {
            return Err(AppError::bad_request(Message::required("description")));
        }
        if count_chars(description) > MAX_DRAFT_DESCRIPTION_CHARS {
            return Err(AppError::bad_request(Message::too_long(
                "description",
                MAX_DRAFT_DESCRIPTION_CHARS,
            )));
        }
        let language = request.language.as_deref().unwrap_or("en-US").to_owned();
        if !ALL_LANGUAGES.contains(&language.as_str()) {
            return Err(AppError::bad_request(Message::one_of(
                "language",
                ALL_LANGUAGES,
            )));
        }
        validate_language_ready(&language).map_err(AppError::bad_request)?;
        let settings = self.settings.resolve().await?;
        if !settings.configured() {
            return Err(AppError::unavailable(MessageKey::AiNotConfigured));
        }
        self.quota.check_and_consume(user_id).await?;
        let raw = self
            .client
            .chat_json(
                &settings,
                DRAFT_SYSTEM_PROMPT,
                description,
                MAX_DRAFT_TOKENS,
            )
            .await
            .map_err(|_| AppError::unavailable(MessageKey::DraftUnavailable))?;
        let id = format!("custom_{}", Uuid::new_v4().simple());
        parse_draft_payload(&raw, &id, &language)
    }

    fn guidance(&self, scenario_id: Option<&str>, scenario: &Scenario) -> Option<String> {
        if scenario.source != "preset" {
            return None;
        }
        let id = scenario_id?;
        self.catalog
            .guidance(id)
            .filter(|value| !value.trim().is_empty())
            .map(ToOwned::to_owned)
    }
}

fn escape_prompt_delimiters(value: &str) -> String {
    let mut escaped = value.to_owned();
    for delimiter in [
        "[BEGIN SCENARIO DATA]",
        "[END SCENARIO DATA]",
        "[BEGIN INTERVIEW MATERIAL]",
        "[END INTERVIEW MATERIAL]",
    ] {
        let full_width = delimiter.replace('[', "［").replace(']', "］");
        escaped = escaped.replace(delimiter, &full_width);
    }
    escaped
}

#[derive(Debug, Deserialize, Default)]
struct LlmTurnPayload {
    #[serde(default)]
    reply: String,
    #[serde(default)]
    reply_translation: Option<String>,
    #[serde(default)]
    mood: Option<String>,
    #[serde(default)]
    feedback: Option<Feedback>,
    #[serde(default)]
    next_lines: Vec<Expression>,
}

fn parse_turn_payload(raw: &str) -> Result<TurnResponse, String> {
    let payload: LlmTurnPayload =
        serde_json::from_str(&strip_code_fences(raw)).map_err(|error| error.to_string())?;
    let reply = trim_reply(&payload.reply);
    if reply.is_empty() {
        return Err("coach reply was empty".to_owned());
    }
    let mood = payload
        .mood
        .as_deref()
        .map(|value| value.trim().to_ascii_lowercase())
        .filter(|value| mood_valid(value))
        .unwrap_or_else(|| "neutral".to_owned());
    Ok(TurnResponse {
        reply,
        reply_translation: trim_optional(payload.reply_translation),
        mood,
        feedback: normalize_feedback(payload.feedback),
        next_lines: payload.next_lines,
        ..Default::default()
    })
}

fn normalize_feedback(feedback: Option<Feedback>) -> Option<Feedback> {
    feedback.map(|mut feedback| {
        if feedback.corrections.is_empty() {
            feedback.corrections = Vec::new();
        }
        if feedback.expressions.is_empty() {
            feedback.expressions = Vec::new();
        }
        feedback
    })
}

fn trim_optional(value: Option<String>) -> Option<String> {
    value.and_then(|value| {
        let trimmed = value.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    })
}

fn summary_language(scenario: &Scenario, override_language: Option<&str>) -> String {
    override_language.unwrap_or(&scenario.language).to_owned()
}

fn summary_target_language(language: Option<&str>) -> &'static str {
    if language.is_some_and(|value| value.starts_with("en")) {
        "English"
    } else {
        "Chinese"
    }
}

fn summary_stats(history: &[super::model::Turn]) -> SummaryStats {
    let mut stats = SummaryStats::default();
    for turn in history {
        if turn.role != "user" {
            continue;
        }
        stats.turns += 1;
        stats.user_chars += count_chars(&turn.content) as u32;
    }
    stats
}

#[derive(Debug, Deserialize, Default)]
struct LlmSummaryPayload {
    #[serde(default)]
    overall_zh: String,
    #[serde(default)]
    overall_en: String,
    #[serde(default)]
    strengths: Vec<String>,
    #[serde(default)]
    improvements: Vec<String>,
    #[serde(default)]
    expressions: Vec<Expression>,
    #[serde(default)]
    interview_feedback: Option<InterviewFeedback>,
}

fn parse_summary_payload(raw: &str, stats: SummaryStats) -> Result<SummaryResponse, AppError> {
    let payload: LlmSummaryPayload =
        serde_json::from_str(&strip_code_fences(raw)).map_err(|error| {
            AppError::bad_request(Message::new(MessageKey::SummaryInvalidJson).arg("error", error))
        })?;
    if payload.overall_zh.trim().is_empty() && payload.overall_en.trim().is_empty() {
        return Err(AppError::bad_request(MessageKey::SummaryEmpty));
    }
    let interview_feedback = payload.interview_feedback;
    Ok(SummaryResponse {
        overall_zh: payload.overall_zh,
        overall_en: payload.overall_en,
        strengths: payload
            .strengths
            .into_iter()
            .take(MAX_SUMMARY_ITEMS)
            .collect(),
        improvements: payload
            .improvements
            .into_iter()
            .take(MAX_SUMMARY_ITEMS)
            .collect(),
        expressions: payload
            .expressions
            .into_iter()
            .take(MAX_SUMMARY_ITEMS)
            .collect(),
        stats,
        interview_feedback,
    })
}

#[derive(Debug, Deserialize, Default)]
struct TranslatePayload {
    #[serde(default)]
    translation: String,
}

fn parse_translation(raw: &str) -> Result<String, String> {
    let payload: TranslatePayload =
        serde_json::from_str(&strip_code_fences(raw)).map_err(|error| error.to_string())?;
    let translation = payload.translation.trim();
    if translation.is_empty() {
        return Err("empty translation".to_owned());
    }
    Ok(translation.to_owned())
}

#[derive(Debug, Deserialize, Default)]
struct LlmDraftPayload {
    #[serde(default)]
    category: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    persona: super::model::Persona,
    #[serde(default)]
    setting: String,
    #[serde(default)]
    opening_line: String,
    #[serde(default)]
    opening_line_translation: Option<String>,
    #[serde(default)]
    opening_next_lines: Vec<Expression>,
    #[serde(default)]
    focus_points: Vec<String>,
    #[serde(default)]
    difficulty: String,
    #[serde(default)]
    max_turns: u32,
}

fn parse_draft_payload(raw: &str, id: &str, language: &str) -> Result<Scenario, AppError> {
    let payload: LlmDraftPayload =
        serde_json::from_str(&strip_code_fences(raw)).map_err(|error| {
            AppError::bad_request(Message::new(MessageKey::DraftInvalidJson).arg("error", error))
        })?;
    let scenario = Scenario {
        id: id.to_owned(),
        source: "custom".to_owned(),
        category: payload.category,
        language: language.to_owned(),
        title: payload.title,
        description: payload.description,
        persona: payload.persona,
        setting: payload.setting,
        opening_line: payload.opening_line,
        opening_line_translation: payload
            .opening_line_translation
            .map(|value| value.trim().to_owned())
            .unwrap_or_default(),
        opening_next_lines: sanitize_opening_next_lines(payload.opening_next_lines),
        dialogue: Vec::new(),
        focus_points: payload.focus_points,
        difficulty: payload.difficulty,
        max_turns: payload.max_turns,
    };
    validate_scenario(scenario).map_err(AppError::bad_request)
}

fn sanitize_opening_next_lines(lines: Vec<Expression>) -> Vec<Expression> {
    let mut out = Vec::with_capacity(MAX_OPENING_SUGGESTIONS);
    for line in lines {
        let text = line.text.trim();
        if text.is_empty() || count_chars(text) > MAX_OPENING_SUGGESTION_CHARS {
            continue;
        }
        out.push(Expression {
            text: text.to_owned(),
            translation: line.translation.trim().to_owned(),
        });
        if out.len() == MAX_OPENING_SUGGESTIONS {
            break;
        }
    }
    out
}
