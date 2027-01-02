pub mod app_error;
pub mod cache_cleanup;
mod coach;
mod coach_quota;
pub mod coach_scenarios;
pub mod course_podcast;
pub mod digital_human;
mod edge_drm;
pub mod error;
mod health;
mod interview_profile;
mod llm_client;
mod llm_settings;
mod podcast;
mod settings;
mod stt;
mod system_decks;
mod tts;
mod typing;
mod vocabulary;
mod youtube_captions;

use std::sync::Arc;

use crate::dao::Repository;

pub use app_error::AppError;
pub use coach::CoachService;
pub use coach_quota::{CoachQuotaService, CoachSettings};
pub use course_podcast::CoursePodcastService;
pub use error::{ApiError, Locale, current_locale, success, with_locale};
pub use health::HealthService;
pub use interview_profile::InterviewProfileService;
pub use llm_settings::LlmSettingsService;
pub use podcast::PodcastService;
pub use settings::SettingsService;
pub use stt::SttService;
pub use system_decks::SystemDecksService;
pub use tts::TtsService;
pub use typing::TypeService;
pub use vocabulary::VocabularyService;

pub(crate) fn strip_code_fences(raw: &str) -> String {
    let trimmed = raw.trim();
    let without_open = trimmed
        .strip_prefix("```json")
        .or_else(|| trimmed.strip_prefix("```"))
        .unwrap_or(trimmed);
    without_open
        .strip_suffix("```")
        .unwrap_or(without_open)
        .trim()
        .to_string()
}

#[derive(Clone)]
pub struct Services {
    pub health: HealthService,
    pub settings: SettingsService,
    pub vocabulary: VocabularyService,
    pub system_decks: SystemDecksService,
    pub coach_quota: CoachQuotaService,
    pub coach: CoachService,
    pub llm_settings: Arc<LlmSettingsService>,
    pub interview_profile: InterviewProfileService,
    pub podcast: PodcastService,
    pub stt: SttService,
    pub tts: TtsService,
    pub typing: TypeService,
}

impl Services {
    pub fn new(repository: Arc<dyn Repository>) -> Self {
        let coach_quota = CoachQuotaService::new(Arc::clone(&repository));
        let llm_settings = Arc::new(LlmSettingsService::new(Arc::clone(&repository)));
        let coach = CoachService::new(
            Arc::clone(&repository),
            coach_quota.clone(),
            Arc::clone(&llm_settings),
        );
        let interview_profile =
            InterviewProfileService::new(coach_quota.clone(), Arc::clone(&llm_settings));
        Self {
            health: HealthService::new(Arc::clone(&repository)),
            settings: SettingsService::new(Arc::clone(&repository)),
            vocabulary: VocabularyService::new(Arc::clone(&repository)),
            system_decks: SystemDecksService::new(Arc::clone(&repository)),
            coach_quota,
            coach,
            llm_settings,
            interview_profile,
            podcast: PodcastService::new(Arc::clone(&repository)),
            stt: SttService::new(Arc::clone(&repository)),
            tts: TtsService::new(Arc::clone(&repository)),
            typing: TypeService::new(Arc::clone(&repository)),
        }
    }
}
