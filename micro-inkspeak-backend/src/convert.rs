//! Conversions between generated proto types and backend models.

use chrono::{DateTime, Utc};

use crate::{
    domain::{
        ApiError,
        digital_human::ClipStatus,
        podcast::{
            PodcastTranslation, PodcastTranslationsRequest, PodcastTranslationsResponse,
            PodcastTurn,
        },
    },
    generated::inkspeak::v1 as pb,
};

fn rfc3339(value: DateTime<Utc>) -> String {
    value.to_rfc3339()
}

pub fn deck_to_pb(value: moyan_backend::models::Deck) -> pb::Deck {
    pb::Deck {
        id: value.id,
        owner_user_id: value.owner_user_id,
        source_key: value.source_key,
        name: value.name,
        description: value.description,
        color: value.color,
        version: value.version,
        sort_order: value.sort_order,
        is_active: value.is_active,
        card_count: value.card_count,
        created_at: rfc3339(value.created_at),
        updated_at: rfc3339(value.updated_at),
    }
}

pub fn example_to_pb(value: moyan_backend::models::CardExample) -> pb::CardExample {
    pb::CardExample {
        id: value.id,
        sentence_en: value.sentence_en,
        translation_zh: value.translation_zh,
    }
}

pub fn example_from_pb(value: pb::CardExampleInput) -> moyan_backend::models::CardExampleInput {
    moyan_backend::models::CardExampleInput {
        id: value.id,
        sentence_en: value.sentence_en,
        translation_zh: value.translation_zh,
    }
}

pub fn card_to_pb(value: moyan_backend::models::Card) -> pb::Card {
    pb::Card {
        id: value.id,
        deck_id: value.deck_id,
        front: value.front,
        back: value.back,
        pronunciation: value.pronunciation,
        tags: value.tags,
        examples: value.examples.into_iter().map(example_to_pb).collect(),
        created_at: rfc3339(value.created_at),
        updated_at: rfc3339(value.updated_at),
    }
}

pub fn progress_to_pb(value: moyan_backend::models::CardProgress) -> pb::CardProgress {
    pb::CardProgress {
        id: value.id,
        owner_user_id: value.owner_user_id,
        card_id: value.card_id,
        srs_status: value.srs_status,
        interval: value.interval,
        repetitions: value.repetitions,
        ease_factor: value.ease_factor,
        due_date: rfc3339(value.due_date),
        last_reviewed_at: value.last_reviewed_at.map(rfc3339),
        created_at: rfc3339(value.created_at),
        updated_at: rfc3339(value.updated_at),
    }
}

pub fn study_card_to_pb(value: moyan_backend::models::StudyCard) -> pb::StudyCard {
    pb::StudyCard {
        card: Some(card_to_pb(value.card)),
        progress: value.progress.map(progress_to_pb),
    }
}

pub fn study_queue_to_pb(value: moyan_backend::models::StudyQueue) -> pb::StudyQueue {
    pb::StudyQueue {
        cards: value.cards.into_iter().map(study_card_to_pb).collect(),
        due_count: value.due_count,
        new_count: value.new_count,
        total_cards: value.total_cards,
        today_reviewed: value.today_reviewed,
    }
}

pub fn review_log_to_pb(value: moyan_backend::models::ReviewLog) -> pb::ReviewLog {
    pb::ReviewLog {
        id: value.id,
        owner_user_id: value.owner_user_id,
        card_id: value.card_id,
        deck_id: value.deck_id,
        rating: value.rating,
        time_ms: value.time_ms,
        reviewed_at: rfc3339(value.reviewed_at),
    }
}

pub fn daily_trend_to_pb(value: moyan_backend::models::DailyTrendPoint) -> pb::DailyTrendPoint {
    pb::DailyTrendPoint {
        date: value.date,
        reviews: value.reviews,
        accuracy: value.accuracy,
    }
}

pub fn settings_to_pb(value: moyan_backend::models::UserSettings) -> pb::UserSettings {
    pb::UserSettings {
        theme: value.theme,
        language: value.language,
        speech_provider: value.speech_provider,
        speech_voice: value.speech_voice,
        speech_zh_voice: value.speech_zh_voice,
        speech_model: value.speech_model,
        speech_speed: value.speech_speed,
        auto_play: value.auto_play,
    }
}

pub fn settings_from_pb(value: pb::UserSettings) -> moyan_backend::models::UserSettings {
    moyan_backend::models::UserSettings {
        theme: value.theme,
        language: value.language,
        speech_provider: value.speech_provider,
        speech_voice: value.speech_voice,
        speech_zh_voice: value.speech_zh_voice,
        speech_model: value.speech_model,
        speech_speed: value.speech_speed,
        auto_play: value.auto_play,
    }
}

pub fn app_config_to_pb(value: moyan_backend::models::AppConfigResponse) -> pb::AppRemoteConfig {
    pb::AppRemoteConfig {
        podcast: Some(pb::PodcastConfig {
            app_enabled: value.podcast.app_enabled,
            web_enabled: value.podcast.web_enabled,
            youtube_api_key: value.podcast.youtube_api_key,
        }),
    }
}

pub fn podcast_resolved_to_pb(
    value: moyan_backend::models::PodcastResolveResponse,
) -> pb::PodcastResolved {
    pb::PodcastResolved {
        video_id: value.video_id,
        title: value.title,
        channel: value.channel,
        duration_sec: value.duration_sec,
        thumbnail: value.thumbnail,
        audio_url: value.audio_url,
        captions: value
            .captions
            .into_iter()
            .map(|caption| pb::TimedCaption {
                start_ms: caption.start_ms,
                end_ms: caption.end_ms,
                text: caption.text,
            })
            .collect(),
    }
}

pub fn podcast_translated_to_pb(
    value: moyan_backend::models::PodcastTranslateResponse,
) -> pb::TranslatePodcastResponse {
    pb::TranslatePodcastResponse {
        video_id: value.video_id,
        translations: value.translations,
        caption_hash: value.caption_hash.to_string(),
        result: None,
    }
}

pub fn persona_to_pb(value: moyan_backend::models::CoachPersona) -> pb::CoachPersona {
    pb::CoachPersona {
        name: value.name,
        role: value.role,
        locale: value.locale,
        tone: value.tone,
    }
}

pub fn expression_to_pb(value: moyan_backend::models::CoachExpression) -> pb::CoachExpression {
    pb::CoachExpression {
        en: value.en,
        zh: value.zh,
    }
}

pub fn correction_to_pb(value: moyan_backend::models::CoachCorrection) -> pb::CoachCorrection {
    pb::CoachCorrection {
        original: value.original,
        corrected: value.corrected,
        explanation_zh: value.explanation_zh,
    }
}

pub fn phrasing_to_pb(
    value: moyan_backend::models::CoachBetterPhrasing,
) -> pb::CoachBetterPhrasing {
    pb::CoachBetterPhrasing {
        original: value.original,
        natural: value.natural,
        note_zh: value.note_zh,
    }
}

pub fn feedback_to_pb(value: moyan_backend::models::CoachFeedback) -> pb::CoachFeedback {
    pb::CoachFeedback {
        corrections: value
            .corrections
            .into_iter()
            .map(correction_to_pb)
            .collect(),
        better_phrasing: value.better_phrasing.map(phrasing_to_pb),
        expressions: value
            .expressions
            .into_iter()
            .map(expression_to_pb)
            .collect(),
    }
}

pub fn scenario_to_pb(value: moyan_backend::models::CoachScenario) -> pb::CoachScenario {
    pb::CoachScenario {
        id: value.id,
        source: match value.source {
            moyan_backend::models::CoachScenarioSource::Preset => "preset",
            moyan_backend::models::CoachScenarioSource::Custom => "custom",
        }
        .to_owned(),
        category: match value.category {
            moyan_backend::models::CoachCategory::Daily => "daily",
            moyan_backend::models::CoachCategory::Engineering => "engineering",
            moyan_backend::models::CoachCategory::HighStakes => "high_stakes",
        }
        .to_owned(),
        title: value.title,
        description: value.description,
        persona: Some(persona_to_pb(value.persona)),
        setting: value.setting,
        opening_line: value.opening_line,
        opening_line_zh: value.opening_line_zh,
        opening_next_lines: value
            .opening_next_lines
            .into_iter()
            .map(expression_to_pb)
            .collect(),
        focus_points: value.focus_points,
        difficulty: value.difficulty,
        max_turns: value.max_turns,
    }
}

fn parse_source(raw: &str) -> Result<moyan_backend::models::CoachScenarioSource, ApiError> {
    match raw.trim() {
        "preset" => Ok(moyan_backend::models::CoachScenarioSource::Preset),
        "custom" => Ok(moyan_backend::models::CoachScenarioSource::Custom),
        _ => Err(ApiError::bad_request(
            "scenario.source must be preset or custom",
            "scenario.source 只能是 preset 或 custom",
        )),
    }
}

fn parse_category(raw: &str) -> Result<moyan_backend::models::CoachCategory, ApiError> {
    match raw.trim() {
        "daily" => Ok(moyan_backend::models::CoachCategory::Daily),
        "engineering" => Ok(moyan_backend::models::CoachCategory::Engineering),
        "high_stakes" => Ok(moyan_backend::models::CoachCategory::HighStakes),
        _ => Err(ApiError::bad_request(
            "scenario.category is invalid",
            "scenario.category 无效",
        )),
    }
}

fn parse_role(raw: &str) -> Result<moyan_backend::models::CoachRole, ApiError> {
    match raw.trim() {
        "coach" => Ok(moyan_backend::models::CoachRole::Coach),
        "user" => Ok(moyan_backend::models::CoachRole::User),
        _ => Err(ApiError::bad_request(
            "history role must be coach or user",
            "history role 只能是 coach 或 user",
        )),
    }
}

fn parse_mode(raw: &str) -> Result<moyan_backend::models::CoachMode, ApiError> {
    match raw.trim() {
        "" | "feedback" => Ok(moyan_backend::models::CoachMode::Feedback),
        "immersion" => Ok(moyan_backend::models::CoachMode::Immersion),
        _ => Err(ApiError::bad_request(
            "coach_mode must be feedback or immersion",
            "coach_mode 只能是 feedback 或 immersion",
        )),
    }
}

pub fn scenario_from_pb(
    value: pb::CoachScenario,
) -> Result<moyan_backend::models::CoachScenario, ApiError> {
    let persona = value.persona.unwrap_or_default();
    Ok(moyan_backend::models::CoachScenario {
        id: value.id,
        source: parse_source(&value.source)?,
        category: parse_category(&value.category)?,
        title: value.title,
        description: value.description,
        persona: moyan_backend::models::CoachPersona {
            name: persona.name,
            role: persona.role,
            locale: if persona.locale.is_empty() {
                "en-US".to_owned()
            } else {
                persona.locale
            },
            tone: if persona.tone.is_empty() {
                "friendly".to_owned()
            } else {
                persona.tone
            },
        },
        setting: if value.setting.is_empty() {
            "meeting".to_owned()
        } else {
            value.setting
        },
        opening_line: value.opening_line,
        opening_line_zh: value.opening_line_zh,
        opening_next_lines: value
            .opening_next_lines
            .into_iter()
            .map(|expression| moyan_backend::models::CoachExpression {
                en: expression.en,
                zh: expression.zh,
            })
            .collect(),
        focus_points: value.focus_points,
        difficulty: if value.difficulty.is_empty() {
            "core".to_owned()
        } else {
            value.difficulty
        },
        max_turns: value.max_turns,
    })
}

pub fn turn_from_pb(value: pb::CoachTurn) -> Result<moyan_backend::models::CoachTurn, ApiError> {
    Ok(moyan_backend::models::CoachTurn {
        role: parse_role(&value.role)?,
        content: value.content,
    })
}

pub fn interview_from_pb(value: pb::InterviewContext) -> moyan_backend::models::InterviewContext {
    moyan_backend::models::InterviewContext {
        kind: value.kind,
        profile: value.profile,
    }
}

pub fn turn_request_from_pb(
    value: pb::TurnRequest,
) -> Result<moyan_backend::models::CoachTurnRequest, ApiError> {
    let scenario = value
        .scenario
        .ok_or_else(|| ApiError::bad_request("scenario is required", "scenario 不能为空"))?;
    Ok(moyan_backend::models::CoachTurnRequest {
        scenario: scenario_from_pb(scenario)?,
        scenario_id: value.scenario_id,
        history: value
            .history
            .into_iter()
            .map(turn_from_pb)
            .collect::<Result<Vec<_>, _>>()?,
        user_text: value.user_text,
        completed_turns: value.completed_turns,
        coach_mode: parse_mode(&value.coach_mode)?,
        locale: value.locale,
        interview: value.interview.map(interview_from_pb),
    })
}

pub fn summary_request_from_pb(
    value: pb::SummaryRequest,
) -> Result<moyan_backend::models::CoachSummaryRequest, ApiError> {
    let scenario = value
        .scenario
        .ok_or_else(|| ApiError::bad_request("scenario is required", "scenario 不能为空"))?;
    Ok(moyan_backend::models::CoachSummaryRequest {
        scenario: scenario_from_pb(scenario)?,
        scenario_id: value.scenario_id,
        history: value
            .history
            .into_iter()
            .map(turn_from_pb)
            .collect::<Result<Vec<_>, _>>()?,
        locale: value.locale,
        interview: value.interview.map(interview_from_pb),
    })
}

pub fn turn_response_to_pb(
    value: moyan_backend::models::CoachTurnResponse,
) -> pb::CoachTurnResponse {
    pb::CoachTurnResponse {
        reply: value.reply,
        reply_zh: value.reply_zh,
        mood: value.mood,
        turn_index: value.turn_index,
        limit_reached: value.limit_reached,
        feedback: value.feedback.map(feedback_to_pb),
        next_lines: value.next_lines.into_iter().map(expression_to_pb).collect(),
    }
}

pub fn summary_to_pb(
    value: moyan_backend::models::CoachSummaryResponse,
) -> pb::CoachSummaryResponse {
    pb::CoachSummaryResponse {
        overall_zh: value.overall_zh,
        overall_en: value.overall_en,
        strengths: value.strengths,
        improvements: value.improvements,
        expressions: value
            .expressions
            .into_iter()
            .map(expression_to_pb)
            .collect(),
        stats: Some(pb::CoachSummaryStats {
            turns: value.stats.turns,
            user_chars: value.stats.user_chars,
            corrections: value.stats.corrections,
        }),
        interview_feedback: value
            .interview_feedback
            .map(|feedback| pb::InterviewFeedback {
                star_structure: feedback.star_structure,
                quantified_impact: feedback.quantified_impact,
                weak_spots: feedback.weak_spots,
            }),
    }
}

fn parse_type_time(value: &str, field: &str) -> Result<DateTime<Utc>, ApiError> {
    DateTime::parse_from_rfc3339(value)
        .map(|value| value.with_timezone(&Utc))
        .map_err(|_| {
            ApiError::bad_request(
                format!("{field} must be an RFC3339 timestamp"),
                format!("{field} 必须是 RFC3339 时间"),
            )
        })
}

pub fn type_session_from_pb(
    value: pb::TypeSession,
) -> Result<moyan_backend::models::TypeSession, ApiError> {
    Ok(moyan_backend::models::TypeSession {
        id: value.id,
        deck_id: value.deck_id,
        deck_name: value.deck_name,
        mode: value.mode,
        total_cards: value.total_cards,
        completed: value.completed,
        skipped: value.skipped,
        egregious_count: value.egregious_count,
        avg_accuracy: value.avg_accuracy,
        avg_wpm: value.avg_wpm,
        duration_ms: value.duration_ms,
        created_at: parse_type_time(&value.created_at, "session.created_at")?,
    })
}

pub fn type_session_to_pb(value: moyan_backend::models::TypeSession) -> pb::TypeSession {
    pb::TypeSession {
        id: value.id,
        deck_id: value.deck_id,
        deck_name: value.deck_name,
        mode: value.mode,
        total_cards: value.total_cards,
        completed: value.completed,
        skipped: value.skipped,
        egregious_count: value.egregious_count,
        avg_accuracy: value.avg_accuracy,
        avg_wpm: value.avg_wpm,
        duration_ms: value.duration_ms,
        created_at: rfc3339(value.created_at),
    }
}

pub fn type_entry_from_pb(
    value: pb::TypeEntry,
) -> Result<moyan_backend::models::TypeEntry, ApiError> {
    Ok(moyan_backend::models::TypeEntry {
        id: value.id,
        card_id: value.card_id,
        deck_id: value.deck_id,
        mode: value.mode,
        correct_chars: value.correct_chars,
        wrong_chars: value.wrong_chars,
        accuracy: value.accuracy,
        wpm: value.wpm,
        duration_ms: value.duration_ms,
        egregious: value.egregious,
        created_at: parse_type_time(&value.created_at, "entry.created_at")?,
    })
}

pub fn type_daily_trend_to_pb(value: moyan_backend::models::TypeDailyTrend) -> pb::TypeDailyTrend {
    pb::TypeDailyTrend {
        date: value.date,
        sessions: value.sessions,
        avg_accuracy: value.avg_accuracy,
        avg_wpm: value.avg_wpm,
    }
}

pub fn type_mastery_to_pb(value: moyan_backend::models::TypeMastery) -> pb::TypeMastery {
    pb::TypeMastery {
        card_id: value.card_id,
        accuracy: value.accuracy,
        egregious_count: value.egregious_count,
        score: value.score,
        last_practiced_at: value.last_practiced_at.map(rfc3339),
        front: value.front,
        correct_chars: value.correct_chars,
        wrong_chars: value.wrong_chars,
    }
}

pub fn type_deck_accuracy_to_pb(
    value: moyan_backend::models::TypeDeckAccuracy,
) -> pb::TypeDeckAccuracy {
    pb::TypeDeckAccuracy {
        deck_id: value.deck_id,
        accuracy: value.accuracy,
        correct_chars: value.correct_chars,
        wrong_chars: value.wrong_chars,
        entries: value.entries,
    }
}

pub fn typed_char_state_to_pb(value: moyan_backend::models::TypedCharState) -> pb::TypedCharState {
    pb::TypedCharState {
        state: value.state,
        input_char: value.input_char,
    }
}

fn typed_char_state_from_pb(value: pb::TypedCharState) -> moyan_backend::models::TypedCharState {
    moyan_backend::models::TypedCharState {
        state: value.state,
        input_char: value.input_char,
    }
}

pub fn type_resume_to_pb(value: moyan_backend::models::TypeResume) -> pb::TypeResume {
    pb::TypeResume {
        deck_id: value.deck_id,
        deck_name: value.deck_name,
        mode: value.mode,
        card_id: value.card_id,
        target: value.target,
        char_index: value.char_index,
        correct_chars: value.correct_chars,
        wrong_chars: value.wrong_chars,
        typed_states: value
            .typed_states
            .into_iter()
            .map(typed_char_state_to_pb)
            .collect(),
        updated_at: rfc3339(value.updated_at),
    }
}

pub fn type_resume_from_pb(
    value: pb::TypeResume,
) -> Result<moyan_backend::models::TypeResume, ApiError> {
    Ok(moyan_backend::models::TypeResume {
        deck_id: value.deck_id,
        deck_name: value.deck_name,
        mode: value.mode,
        card_id: value.card_id,
        target: value.target,
        char_index: value.char_index,
        correct_chars: value.correct_chars,
        wrong_chars: value.wrong_chars,
        typed_states: value
            .typed_states
            .into_iter()
            .map(typed_char_state_from_pb)
            .collect(),
        updated_at: parse_type_time(&value.updated_at, "resume.updated_at")?,
    })
}

pub fn type_mistake_to_pb(value: moyan_backend::models::TypeMistake) -> pb::TypeMistake {
    pb::TypeMistake {
        card_id: value.card_id,
        deck_id: value.deck_id,
        wrong_count: value.wrong_count,
        created_at: rfc3339(value.created_at),
        last_wrong_at: rfc3339(value.last_wrong_at),
        card: Some(card_to_pb(value.card)),
        progress: value.progress.map(progress_to_pb),
        correct_chars: value.correct_chars,
        wrong_chars: value.wrong_chars,
        accuracy: value.accuracy,
        egregious_count: value.egregious_count,
    }
}

pub fn course_request_from_pb(
    request: pb::PodcastTranslationsRequest,
) -> PodcastTranslationsRequest {
    PodcastTranslationsRequest {
        episode_id: request.episode_id,
        source_hash: request.source_hash,
        title: request.title,
        turns: request
            .turns
            .into_iter()
            .map(|turn| PodcastTurn {
                speaker: turn.speaker,
                text: turn.text,
            })
            .collect(),
    }
}

pub fn course_translation_to_pb(value: PodcastTranslation) -> pb::PodcastTranslation {
    pb::PodcastTranslation {
        turn_index: value.turn_index,
        speaker: value.speaker,
        source_text: value.source_text,
        translation: value.translation,
    }
}

pub fn course_response_to_pb(
    value: PodcastTranslationsResponse,
) -> pb::PodcastTranslationsResponse {
    pb::PodcastTranslationsResponse {
        episode_id: value.episode_id,
        source_hash: value.source_hash,
        translations: value
            .translations
            .into_iter()
            .map(course_translation_to_pb)
            .collect(),
        cached: value.cached,
        result: None,
    }
}

pub fn clip_to_pb(value: ClipStatus) -> pb::PodcastClip {
    pb::PodcastClip {
        key: value.key,
        status: value.status,
        url: value.url,
        error: value.error,
        queue_position: value.queue_position,
        version: value.version,
    }
}
