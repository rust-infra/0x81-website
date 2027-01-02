//! Input guards ported from `rehearse-backend/internal/coach/guards.go`.

use std::collections::{HashMap, HashSet};

use super::i18n::{Message, MessageKey};
use super::model::{
    ALL_CATEGORIES, ALL_LANGUAGES, ALL_SOURCES, MATERIAL_KINDS, MaterialContext, Scenario, Turn,
    TurnResponse, language_is_chinese,
};

pub const MAX_HISTORY_TURNS: usize = 40;
pub const MAX_TOTAL_CHARS: usize = 12_000;
pub const MAX_USER_TEXT_CHARS: usize = 2_000;
pub const MAX_MATERIAL_CHARS: usize = 3_000;
pub const MAX_REPLY_CHARS: usize = 240;
pub const MAX_FOCUS_POINTS: usize = 5;
pub const MAX_FOCUS_POINT_SIZE: usize = 40;
pub const MAX_NEXT_LINES: usize = 2;
pub const MAX_DIALOGUE_TURNS: usize = 40;
pub const MAX_DIALOGUE_TURN_CHARS: usize = 1_200;
pub const MAX_DIALOGUE_CHARS: usize = 12_000;
pub const MAX_TURN_TOKENS: usize = 3_000;
pub const MIN_TURNS: u32 = 3;
pub const MAX_TURNS: u32 = 20;

pub const TONES: &[&str] = &["friendly", "neutral", "direct", "challenging"];
pub const SETTINGS: &[&str] = &["meeting", "one_on_one", "coffee_chat", "phone_call"];
pub const DIFFICULTIES: &[&str] = &["easy", "core", "challenge"];

pub fn validate_scenario(input: Scenario) -> Result<Scenario, Message> {
    check_len("id", &input.id, 80)?;
    check_len("title", &input.title, 60)?;
    check_len("description", &input.description, 200)?;
    check_len("persona.name", &input.persona.name, 30)?;
    check_len("persona.role", &input.persona.role, 60)?;
    check_len("opening_line", &input.opening_line, 200)?;

    if !ALL_SOURCES.contains(&input.source.as_str()) {
        return Err(Message::one_of("source", ALL_SOURCES));
    }
    if !ALL_CATEGORIES.contains(&input.category.as_str()) {
        return Err(Message::one_of("category", ALL_CATEGORIES));
    }
    if !ALL_LANGUAGES.contains(&input.language.as_str()) {
        return Err(Message::one_of("language", ALL_LANGUAGES));
    }
    if let Some(accent) = input.persona.accent.as_deref()
        && !ALL_LANGUAGES.contains(&accent)
    {
        return Err(Message::new(MessageKey::FieldOneOf)
            .arg("field", "persona.accent")
            .arg("allowed", format!("{} or null", ALL_LANGUAGES.join(", "))));
    }
    check_enum("persona.tone", &input.persona.tone, TONES)?;
    check_enum("setting", &input.setting, SETTINGS)?;
    check_enum("difficulty", &input.difficulty, DIFFICULTIES)?;

    if input.focus_points.len() > MAX_FOCUS_POINTS {
        return Err(Message::new(MessageKey::FocusPointsTooMany).arg("max", MAX_FOCUS_POINTS));
    }
    for point in &input.focus_points {
        check_len("focus_points[]", point, MAX_FOCUS_POINT_SIZE)?;
    }
    if input.dialogue.len() > MAX_DIALOGUE_TURNS {
        return Err(Message::new(MessageKey::DialogueTooManyTurns).arg("max", MAX_DIALOGUE_TURNS));
    }
    let mut dialogue_chars = 0usize;
    for turn in &input.dialogue {
        if turn.role != "coach" && turn.role != "user" {
            return Err(Message::one_of("dialogue[].role", &["coach", "user"]));
        }
        if turn.content.trim().is_empty() {
            return Err(Message::must_not_be_empty("dialogue[].content"));
        }
        check_len("dialogue[].content", &turn.content, MAX_DIALOGUE_TURN_CHARS)?;
        dialogue_chars += turn.content.chars().count();
    }
    if dialogue_chars > MAX_DIALOGUE_CHARS {
        return Err(Message::too_long("dialogue", MAX_DIALOGUE_CHARS));
    }
    let mut out = input;
    out.max_turns = out.max_turns.clamp(MIN_TURNS, MAX_TURNS);
    Ok(out)
}

pub fn validate_history(history: &[Turn], user_text: &str) -> Result<(), Message> {
    validate_turn_roles(history)?;
    if history.len() > MAX_HISTORY_TURNS {
        return Err(Message::new(MessageKey::HistoryTooManyTurns).arg("max", MAX_HISTORY_TURNS));
    }
    if count_chars(user_text) > MAX_USER_TEXT_CHARS {
        return Err(Message::too_long("user_text", MAX_USER_TEXT_CHARS));
    }
    if user_text.trim().is_empty() {
        return Err(Message::required("user_text"));
    }
    let total = count_chars(user_text)
        + history
            .iter()
            .map(|turn| count_chars(&turn.content))
            .sum::<usize>();
    if total > MAX_TOTAL_CHARS {
        return Err(Message::new(MessageKey::HistoryAndUserTextTooLong).arg("max", MAX_TOTAL_CHARS));
    }
    Ok(())
}

pub fn validate_summary_history(history: &[Turn]) -> Result<(), Message> {
    validate_turn_roles(history)?;
    if history.is_empty() {
        return Err(Message::required("history"));
    }
    if history.len() > MAX_HISTORY_TURNS {
        return Err(Message::new(MessageKey::HistoryTooLong));
    }
    let total: usize = history.iter().map(|turn| count_chars(&turn.content)).sum();
    if total > MAX_TOTAL_CHARS {
        return Err(Message::too_long("history", MAX_TOTAL_CHARS));
    }
    Ok(())
}

pub fn validate_language_ready(language: &str) -> Result<(), Message> {
    if language_is_chinese(language) {
        return Err(Message::new(MessageKey::ChinesePromptNotReady));
    }
    Ok(())
}

fn validate_turn_roles(history: &[Turn]) -> Result<(), Message> {
    for (index, turn) in history.iter().enumerate() {
        if turn.role != "coach" && turn.role != "user" {
            return Err(Message::one_of(
                format!("history[{index}].role"),
                &["coach", "user"],
            ));
        }
    }
    Ok(())
}

pub fn validate_material(material: &MaterialContext) -> Result<(), Message> {
    if !MATERIAL_KINDS.contains(&material.kind.as_str()) {
        return Err(Message::one_of("material.kind", MATERIAL_KINDS));
    }
    if material.profile.trim().is_empty() {
        return Err(Message::required("material.profile"));
    }
    if count_chars(&material.profile) > MAX_MATERIAL_CHARS {
        return Err(Message::too_long("material.profile", MAX_MATERIAL_CHARS));
    }
    Ok(())
}

pub fn next_turn_index(
    history: &[Turn],
    completed_turns: Option<u32>,
    max_turns: u32,
) -> Result<u32, Message> {
    let inferred = history.iter().filter(|turn| turn.role == "user").count() as u32;
    let previous = completed_turns.map_or(inferred, |completed| completed.max(inferred));
    if previous >= max_turns {
        return Err(Message::new(MessageKey::TurnLimitReached).arg("max_turns", max_turns));
    }
    Ok(previous + 1)
}

pub fn sanitize_next_lines(
    lines: &[super::model::Expression],
    feedback: Option<&super::model::Feedback>,
    reply: &str,
) -> Vec<super::model::Expression> {
    let mut blocked = HashSet::new();
    let mut add_blocked = |value: &str| {
        let normalized = normalize_phrase(value);
        if !normalized.is_empty() {
            blocked.insert(normalized);
        }
    };
    add_blocked(reply);
    if let Some(feedback) = feedback {
        for correction in &feedback.corrections {
            add_blocked(&correction.original);
            add_blocked(&correction.corrected);
        }
        if let Some(phrasing) = &feedback.better_phrasing {
            add_blocked(&phrasing.original);
            add_blocked(&phrasing.natural);
        }
        for expression in &feedback.expressions {
            add_blocked(&expression.text);
        }
    }

    let mut out = Vec::with_capacity(MAX_NEXT_LINES);
    let mut seen = HashSet::new();
    for line in lines {
        let text = line.text.trim();
        let translation = line.translation.trim();
        let normalized = normalize_phrase(text);
        if text.is_empty() || translation.is_empty() || normalized.is_empty() {
            continue;
        }
        if blocked.contains(&normalized) || !seen.insert(normalized) {
            continue;
        }
        out.push(super::model::Expression {
            text: text.to_owned(),
            translation: translation.to_owned(),
        });
        if out.len() == MAX_NEXT_LINES {
            break;
        }
    }
    out
}

pub fn trim_reply(text: &str) -> String {
    let trimmed = text.trim();
    if count_chars(trimmed) <= MAX_REPLY_CHARS {
        return trimmed.to_owned();
    }
    let runes: Vec<char> = trimmed.chars().take(MAX_REPLY_CHARS).collect();
    let mut boundary = runes.len();
    for index in (0..runes.len()).rev() {
        if matches!(runes[index], '.' | '!' | '?') {
            boundary = index + 1;
            break;
        }
    }
    if boundary == runes.len() {
        for index in (0..runes.len()).rev() {
            if runes[index].is_whitespace() {
                boundary = index;
                break;
            }
        }
    }
    runes[..boundary]
        .iter()
        .collect::<String>()
        .trim()
        .to_owned()
}

pub fn strip_code_fences(raw: &str) -> String {
    let trimmed = raw.trim();
    let without_open = trimmed
        .strip_prefix("```json")
        .or_else(|| trimmed.strip_prefix("```"))
        .unwrap_or(trimmed);
    let without_close = without_open.strip_suffix("```").unwrap_or(without_open);
    without_close.trim().to_owned()
}

pub fn build_transcript(history: &[Turn], user_text: &str) -> String {
    let mut out = String::from("Conversation so far:\n");
    for turn in history {
        let speaker = if turn.role == "user" { "USER" } else { "COACH" };
        out.push_str(&format!("{speaker}: {}\n", turn.content));
    }
    out.push_str(&format!("USER (latest): {user_text}\n"));
    out.push_str("Respond as the coach with the JSON object described in your instructions.");
    out
}

pub fn degraded_response(raw: &str, turn_index: u32, limit_reached: bool) -> TurnResponse {
    let reply = if raw.trim().is_empty() {
        "Sorry, could you say that again?".to_owned()
    } else {
        trim_reply(raw)
    };
    TurnResponse {
        reply,
        mood: "neutral".to_owned(),
        turn_index,
        limit_reached,
        feedback: None,
        next_lines: Vec::new(),
        ..Default::default()
    }
}

pub fn normalize_phrase(value: &str) -> String {
    value
        .to_lowercase()
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .collect()
}

pub fn count_chars(value: &str) -> usize {
    value.chars().count()
}

pub fn check_len(field: &str, value: &str, max: usize) -> Result<(), Message> {
    if count_chars(value) > max {
        return Err(Message::too_long(field, max));
    }
    if value.trim().is_empty() {
        return Err(Message::required(field));
    }
    Ok(())
}

pub fn check_enum(field: &str, value: &str, allowed: &[&str]) -> Result<(), Message> {
    if allowed.contains(&value) {
        Ok(())
    } else {
        Err(Message::one_of(field, allowed))
    }
}

pub fn resolve_mode(raw: &str) -> Result<String, Message> {
    if raw.is_empty() {
        return Ok("feedback".to_owned());
    }
    if raw == "feedback" || raw == "immersion" {
        Ok(raw.to_owned())
    } else {
        Err(Message::one_of("mode", &["feedback", "immersion"]))
    }
}

pub fn resolve_language(
    scenario: &Scenario,
    override_language: Option<&str>,
) -> Result<String, Message> {
    let language = override_language.unwrap_or(&scenario.language);
    if !ALL_LANGUAGES.contains(&language) {
        return Err(Message::one_of("language", ALL_LANGUAGES));
    }
    Ok(language.to_owned())
}

pub fn mood_valid(value: &str) -> bool {
    super::model::ALL_MOODS.contains(&value)
}

pub fn field_map(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}
