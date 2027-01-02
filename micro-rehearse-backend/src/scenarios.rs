//! Preset scenario catalog ported from `rehearse-backend/internal/scenarios`.

use serde::Deserialize;

use crate::domain::model::{ALL_CATEGORIES, ALL_LANGUAGES, Expression, Persona, Scenario};

const MIN_TURNS: u32 = 3;
const MAX_TURNS: u32 = 20;

const FILES: &[&str] = &[
    include_str!("../scenarios_data/ask_for_help.json"),
    include_str!("../scenarios_data/bad_news.json"),
    include_str!("../scenarios_data/code_review.json"),
    include_str!("../scenarios_data/design_discussion.json"),
    include_str!("../scenarios_data/incident_sync.json"),
    include_str!("../scenarios_data/interview_behavioral.json"),
    include_str!("../scenarios_data/interview_screening.json"),
    include_str!("../scenarios_data/interview_technical.json"),
    include_str!("../scenarios_data/one_on_one.json"),
    include_str!("../scenarios_data/promotion_defense.json"),
    include_str!("../scenarios_data/remote_small_talk.json"),
    include_str!("../scenarios_data/salary_negotiation.json"),
    include_str!("../scenarios_data/scope_deadline.json"),
    include_str!("../scenarios_data/standup_update.json"),
];

const FAMILIES: &[(&str, &[&str])] = &[
    (
        "interview",
        &[
            "interview_screening",
            "interview_behavioral",
            "interview_technical",
            "salary_negotiation",
        ],
    ),
    ("pitch", &["design_discussion", "promotion_defense"]),
    (
        "hard_talk",
        &["incident_sync", "scope_deadline", "one_on_one", "bad_news"],
    ),
    (
        "daily",
        &[
            "standup_update",
            "code_review",
            "ask_for_help",
            "remote_small_talk",
        ],
    ),
];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ScenarioFile {
    id: String,
    category: String,
    language: String,
    difficulty: String,
    max_turns: u32,
    persona: Persona,
    setting: String,
    title: Bilingual,
    description: Bilingual,
    focus_points: BilingualList,
    openings: Vec<OpeningFile>,
    guidance: String,
}

#[derive(Debug, Deserialize)]
struct Bilingual {
    zh: String,
    en: String,
}

#[derive(Debug, Deserialize)]
struct BilingualList {
    zh: Vec<String>,
    en: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct OpeningFile {
    line: Expression,
    next_lines: Vec<Expression>,
}

impl ScenarioFile {
    fn validate(&self, index: usize) -> Result<(), String> {
        if !ALL_CATEGORIES.contains(&self.category.as_str()) {
            return Err(format!(
                "scenario {index}: unknown category {:?}",
                self.category
            ));
        }
        if !ALL_LANGUAGES.contains(&self.language.as_str()) {
            return Err(format!(
                "scenario {index}: unknown language {:?}",
                self.language
            ));
        }
        if self.max_turns < MIN_TURNS || self.max_turns > MAX_TURNS {
            return Err(format!(
                "scenario {}: max_turns {} out of range",
                self.id, self.max_turns
            ));
        }
        if self.title.zh.is_empty()
            || self.title.en.is_empty()
            || self.description.zh.is_empty()
            || self.description.en.is_empty()
        {
            return Err(format!(
                "scenario {}: title and description need zh/en",
                self.id
            ));
        }
        if self.focus_points.zh.is_empty() || self.focus_points.en.is_empty() {
            return Err(format!("scenario {}: focus_points need zh/en", self.id));
        }
        if self.openings.is_empty() {
            return Err(format!(
                "scenario {}: at least one opening required",
                self.id
            ));
        }
        for opening in &self.openings {
            if opening.line.text.is_empty() {
                return Err(format!("scenario {}: opening line empty", self.id));
            }
            if opening.next_lines.is_empty() {
                return Err(format!("scenario {}: opening has no next_lines", self.id));
            }
            for next in &opening.next_lines {
                if next.text.is_empty() {
                    return Err(format!("scenario {}: next line text empty", self.id));
                }
            }
        }
        if self.guidance.trim().is_empty() {
            return Err(format!("scenario {}: guidance must not be empty", self.id));
        }
        Ok(())
    }
}

pub struct Catalog {
    files: Vec<ScenarioFile>,
}

impl Catalog {
    pub fn load() -> Result<Self, String> {
        let mut files = Vec::with_capacity(FILES.len());
        for (index, raw) in FILES.iter().enumerate() {
            let parsed: ScenarioFile = serde_json::from_str(raw)
                .map_err(|error| format!("parse scenario {index}: {error}"))?;
            parsed.validate(index)?;
            files.push(parsed);
        }
        Ok(Self { files })
    }

    pub fn list(&self, language: &str) -> Vec<Scenario> {
        let mut out = Vec::new();
        for (_, ids) in FAMILIES {
            for id in *ids {
                if let Some(scenario) = self.get(id, language, 0) {
                    out.push(scenario);
                }
            }
        }
        out
    }

    pub fn get(&self, id: &str, language: &str, variant: usize) -> Option<Scenario> {
        let stored = self.files.iter().find(|file| file.id == id)?;
        let opening = if stored.openings.is_empty() {
            return None;
        } else {
            &stored.openings[variant % stored.openings.len()]
        };
        let use_chinese = language == "zh-CN";
        Some(Scenario {
            id: stored.id.clone(),
            source: "preset".to_owned(),
            category: stored.category.clone(),
            language: stored.language.clone(),
            title: pick(use_chinese, &stored.title),
            description: pick(use_chinese, &stored.description),
            persona: stored.persona.clone(),
            setting: stored.setting.clone(),
            opening_line: opening.line.text.clone(),
            opening_line_translation: if use_chinese {
                String::new()
            } else {
                opening.line.translation.clone()
            },
            opening_next_lines: opening
                .next_lines
                .iter()
                .map(|line| Expression {
                    text: line.text.clone(),
                    translation: if use_chinese {
                        String::new()
                    } else {
                        line.translation.clone()
                    },
                })
                .collect(),
            dialogue: Vec::new(),
            focus_points: if use_chinese {
                stored.focus_points.zh.clone()
            } else {
                stored.focus_points.en.clone()
            },
            difficulty: stored.difficulty.clone(),
            max_turns: stored.max_turns,
        })
    }

    pub fn guidance(&self, id: &str) -> Option<&str> {
        self.files
            .iter()
            .find(|file| file.id == id)
            .map(|file| file.guidance.as_str())
    }

    pub fn count(&self) -> usize {
        self.files.len()
    }
}

fn pick(chinese: bool, value: &Bilingual) -> String {
    if chinese {
        value.zh.clone()
    } else {
        value.en.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_loads_and_lists_all_scenarios() {
        let catalog = Catalog::load().expect("catalog");
        assert_eq!(catalog.count(), 14);
        let scenarios = catalog.list("en-US");
        assert_eq!(scenarios.len(), 14);
        assert_eq!(scenarios[0].id, "interview_screening");
        assert!(catalog.guidance("standup_update").is_some());
    }
}
