//! Wire models mirroring `rehearse-backend/internal/model/*.go`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Persona {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub accent: Option<String>,
    #[serde(default)]
    pub tone: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Expression {
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub translation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Turn {
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Scenario {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub language: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub persona: Persona,
    #[serde(default)]
    pub setting: String,
    #[serde(default)]
    pub opening_line: String,
    #[serde(default)]
    pub opening_line_translation: String,
    #[serde(default)]
    pub opening_next_lines: Vec<Expression>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dialogue: Vec<Turn>,
    #[serde(default)]
    pub focus_points: Vec<String>,
    #[serde(default)]
    pub difficulty: String,
    #[serde(default)]
    pub max_turns: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MaterialContext {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub profile: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Correction {
    #[serde(default)]
    pub original: String,
    #[serde(default)]
    pub corrected: String,
    #[serde(default)]
    pub explanation_zh: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BetterPhrasing {
    #[serde(default)]
    pub original: String,
    #[serde(default)]
    pub natural: String,
    #[serde(default)]
    pub note_zh: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Feedback {
    #[serde(default)]
    pub corrections: Vec<Correction>,
    #[serde(default)]
    pub better_phrasing: Option<BetterPhrasing>,
    #[serde(default)]
    pub expressions: Vec<Expression>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TurnRequest {
    #[serde(default)]
    pub scenario: Scenario,
    #[serde(default)]
    pub scenario_id: Option<String>,
    #[serde(default)]
    pub history: Vec<Turn>,
    #[serde(default)]
    pub user_text: String,
    #[serde(default)]
    pub mode: String,
    #[serde(default)]
    pub completed_turns: Option<u32>,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub material: Option<MaterialContext>,
    #[serde(default)]
    pub scripted_reply: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TurnResponse {
    #[serde(default)]
    pub reply: String,
    #[serde(default)]
    pub reply_translation: Option<String>,
    #[serde(default)]
    pub mood: String,
    #[serde(default)]
    pub turn_index: u32,
    #[serde(default)]
    pub limit_reached: bool,
    #[serde(default)]
    pub feedback: Option<Feedback>,
    #[serde(default)]
    pub next_lines: Vec<Expression>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SummaryRequest {
    #[serde(default)]
    pub scenario: Scenario,
    #[serde(default)]
    pub scenario_id: Option<String>,
    #[serde(default)]
    pub history: Vec<Turn>,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub material: Option<MaterialContext>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InterviewFeedback {
    #[serde(default)]
    pub star_structure: String,
    #[serde(default)]
    pub quantified_impact: String,
    #[serde(default)]
    pub weak_spots: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SummaryStats {
    #[serde(default)]
    pub turns: u32,
    #[serde(default)]
    pub user_chars: u32,
    #[serde(default)]
    pub corrections: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SummaryResponse {
    #[serde(default)]
    pub overall_zh: String,
    #[serde(default)]
    pub overall_en: String,
    #[serde(default)]
    pub strengths: Vec<String>,
    #[serde(default)]
    pub improvements: Vec<String>,
    #[serde(default)]
    pub expressions: Vec<Expression>,
    #[serde(default)]
    pub stats: SummaryStats,
    #[serde(default)]
    pub interview_feedback: Option<InterviewFeedback>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TranslateRequest {
    #[serde(default)]
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TranslateResponse {
    #[serde(default)]
    pub translation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ScenarioDraftRequest {
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub language: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MaterialProfileRequest {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MaterialProfileResponse {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub profile: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MaterialTextResponse {
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub char_count: usize,
    #[serde(default)]
    pub likely_scanned: bool,
    #[serde(default)]
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PodcastTranslation {
    #[serde(default)]
    pub turn_index: i32,
    #[serde(default)]
    pub speaker: String,
    #[serde(default)]
    pub source_text: String,
    #[serde(default)]
    pub translation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PodcastTurn {
    #[serde(default)]
    pub speaker: String,
    #[serde(default)]
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PodcastTranslationsRequest {
    #[serde(default)]
    pub episode_id: String,
    #[serde(default)]
    pub source_hash: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub turns: Vec<PodcastTurn>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PodcastTranslationsResponse {
    #[serde(default)]
    pub episode_id: String,
    #[serde(default)]
    pub source_hash: String,
    #[serde(default)]
    pub translations: Vec<PodcastTranslation>,
    #[serde(default)]
    pub cached: bool,
}

pub const ALL_CATEGORIES: &[&str] = &["interview", "pitch", "hard_talk", "daily"];
pub const ALL_LANGUAGES: &[&str] = &["zh-CN", "en-US", "en-GB", "en-IN", "en-AU"];
pub const ALL_SOURCES: &[&str] = &["preset", "custom"];
pub const ALL_MOODS: &[&str] = &["neutral", "friendly", "curious", "encouraging", "concerned"];
pub const MATERIAL_KINDS: &[&str] = &["resume", "job", "resume_job"];
pub const MATERIAL_PROFILE_KINDS: &[&str] = &["resume", "job"];

pub fn language_is_chinese(language: &str) -> bool {
    language == "zh-CN"
}
