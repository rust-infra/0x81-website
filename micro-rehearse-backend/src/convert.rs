//! Conversions between generated proto types and domain models.

use crate::{
    domain::{
        BetterPhrasing, Correction, Expression, Feedback, InterviewFeedback, MaterialContext,
        Persona, PodcastTranslation, PodcastTranslationsRequest, PodcastTranslationsResponse,
        PodcastTurn, Scenario, SummaryRequest, SummaryResponse, SummaryStats, Turn, TurnRequest,
        TurnResponse,
    },
    generated::rehearse::v1 as pb,
};

impl From<pb::Persona> for Persona {
    fn from(value: pb::Persona) -> Self {
        Self {
            name: value.name,
            role: value.role,
            accent: value.accent,
            tone: value.tone,
        }
    }
}

impl From<Persona> for pb::Persona {
    fn from(value: Persona) -> Self {
        Self {
            name: value.name,
            role: value.role,
            accent: value.accent,
            tone: value.tone,
        }
    }
}

impl From<pb::Expression> for Expression {
    fn from(value: pb::Expression) -> Self {
        Self {
            text: value.text,
            translation: value.translation,
        }
    }
}

impl From<Expression> for pb::Expression {
    fn from(value: Expression) -> Self {
        Self {
            text: value.text,
            translation: value.translation,
        }
    }
}

impl From<pb::Turn> for Turn {
    fn from(value: pb::Turn) -> Self {
        Self {
            role: value.role,
            content: value.content,
        }
    }
}

impl From<Turn> for pb::Turn {
    fn from(value: Turn) -> Self {
        Self {
            role: value.role,
            content: value.content,
        }
    }
}

impl From<pb::Scenario> for Scenario {
    fn from(value: pb::Scenario) -> Self {
        Self {
            id: value.id,
            source: value.source,
            category: value.category,
            language: value.language,
            title: value.title,
            description: value.description,
            persona: value.persona.map(Into::into).unwrap_or_default(),
            setting: value.setting,
            opening_line: value.opening_line,
            opening_line_translation: value.opening_line_translation,
            opening_next_lines: value
                .opening_next_lines
                .into_iter()
                .map(Into::into)
                .collect(),
            dialogue: value.dialogue.into_iter().map(Into::into).collect(),
            focus_points: value.focus_points,
            difficulty: value.difficulty,
            max_turns: value.max_turns,
        }
    }
}

impl From<Scenario> for pb::Scenario {
    fn from(value: Scenario) -> Self {
        Self {
            id: value.id,
            source: value.source,
            category: value.category,
            language: value.language,
            title: value.title,
            description: value.description,
            persona: Some(value.persona.into()),
            setting: value.setting,
            opening_line: value.opening_line,
            opening_line_translation: value.opening_line_translation,
            opening_next_lines: value
                .opening_next_lines
                .into_iter()
                .map(Into::into)
                .collect(),
            dialogue: value.dialogue.into_iter().map(Into::into).collect(),
            focus_points: value.focus_points,
            difficulty: value.difficulty,
            max_turns: value.max_turns,
        }
    }
}

impl From<pb::MaterialContext> for MaterialContext {
    fn from(value: pb::MaterialContext) -> Self {
        Self {
            kind: value.kind,
            profile: value.profile,
        }
    }
}

impl From<pb::Correction> for Correction {
    fn from(value: pb::Correction) -> Self {
        Self {
            original: value.original,
            corrected: value.corrected,
            explanation_zh: value.explanation_zh,
        }
    }
}

impl From<Correction> for pb::Correction {
    fn from(value: Correction) -> Self {
        Self {
            original: value.original,
            corrected: value.corrected,
            explanation_zh: value.explanation_zh,
        }
    }
}

impl From<pb::BetterPhrasing> for BetterPhrasing {
    fn from(value: pb::BetterPhrasing) -> Self {
        Self {
            original: value.original,
            natural: value.natural,
            note_zh: value.note_zh,
        }
    }
}

impl From<BetterPhrasing> for pb::BetterPhrasing {
    fn from(value: BetterPhrasing) -> Self {
        Self {
            original: value.original,
            natural: value.natural,
            note_zh: value.note_zh,
        }
    }
}

impl From<pb::Feedback> for Feedback {
    fn from(value: pb::Feedback) -> Self {
        Self {
            corrections: value.corrections.into_iter().map(Into::into).collect(),
            better_phrasing: value.better_phrasing.map(Into::into),
            expressions: value.expressions.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<Feedback> for pb::Feedback {
    fn from(value: Feedback) -> Self {
        Self {
            corrections: value.corrections.into_iter().map(Into::into).collect(),
            better_phrasing: value.better_phrasing.map(Into::into),
            expressions: value.expressions.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<pb::TurnRequest> for TurnRequest {
    fn from(value: pb::TurnRequest) -> Self {
        Self {
            scenario: value.scenario.map(Into::into).unwrap_or_default(),
            scenario_id: value.scenario_id,
            history: value.history.into_iter().map(Into::into).collect(),
            user_text: value.user_text,
            mode: value.mode,
            completed_turns: value.completed_turns,
            language: value.language,
            material: value.material.map(Into::into),
            scripted_reply: value.scripted_reply,
        }
    }
}

impl From<TurnResponse> for pb::TurnResponse {
    fn from(value: TurnResponse) -> Self {
        Self {
            reply: value.reply,
            reply_translation: value.reply_translation,
            mood: value.mood,
            turn_index: value.turn_index,
            limit_reached: value.limit_reached,
            feedback: value.feedback.map(Into::into),
            next_lines: value.next_lines.into_iter().map(Into::into).collect(),
            result: None,
        }
    }
}

impl From<pb::SummaryRequest> for SummaryRequest {
    fn from(value: pb::SummaryRequest) -> Self {
        Self {
            scenario: value.scenario.map(Into::into).unwrap_or_default(),
            scenario_id: value.scenario_id,
            history: value.history.into_iter().map(Into::into).collect(),
            language: value.language,
            material: value.material.map(Into::into),
        }
    }
}

impl From<SummaryStats> for pb::SummaryStats {
    fn from(value: SummaryStats) -> Self {
        Self {
            turns: value.turns,
            user_chars: value.user_chars,
            corrections: value.corrections,
        }
    }
}

impl From<InterviewFeedback> for pb::InterviewFeedback {
    fn from(value: InterviewFeedback) -> Self {
        Self {
            star_structure: value.star_structure,
            quantified_impact: value.quantified_impact,
            weak_spots: value.weak_spots,
        }
    }
}

impl From<SummaryResponse> for pb::SummaryResponse {
    fn from(value: SummaryResponse) -> Self {
        Self {
            overall_zh: value.overall_zh,
            overall_en: value.overall_en,
            strengths: value.strengths,
            improvements: value.improvements,
            expressions: value.expressions.into_iter().map(Into::into).collect(),
            stats: Some(value.stats.into()),
            interview_feedback: value.interview_feedback.map(Into::into),
            result: None,
        }
    }
}

impl From<pb::PodcastTranslationsRequest> for PodcastTranslationsRequest {
    fn from(value: pb::PodcastTranslationsRequest) -> Self {
        Self {
            episode_id: value.episode_id,
            source_hash: value.source_hash,
            title: value.title,
            turns: value
                .turns
                .into_iter()
                .map(|turn| PodcastTurn {
                    speaker: turn.speaker,
                    text: turn.text,
                })
                .collect(),
        }
    }
}

impl From<PodcastTranslation> for pb::PodcastTranslation {
    fn from(value: PodcastTranslation) -> Self {
        Self {
            turn_index: value.turn_index,
            speaker: value.speaker,
            source_text: value.source_text,
            translation: value.translation,
        }
    }
}

impl From<PodcastTranslationsResponse> for pb::PodcastTranslationsResponse {
    fn from(value: PodcastTranslationsResponse) -> Self {
        Self {
            episode_id: value.episode_id,
            source_hash: value.source_hash,
            translations: value.translations.into_iter().map(Into::into).collect(),
            cached: value.cached,
            result: None,
        }
    }
}
