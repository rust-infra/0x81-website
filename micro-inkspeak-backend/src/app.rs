//! Shared application services.

use std::sync::Arc;

use moyan_backend::services::Services as MoyanServices;

use crate::{
    config::Config,
    dao::podcast::PodcastStore,
    domain::{digital_human::DigitalHumanService, podcast::CoursePodcastService},
};

pub struct App {
    pub config: Config,
    pub moyan: Arc<MoyanServices>,
    pub podcast_store: Arc<dyn PodcastStore>,
    pub course_podcast: Arc<CoursePodcastService>,
    pub digital_human: Arc<DigitalHumanService>,
}

impl App {
    pub fn new(
        config: Config,
        moyan: Arc<MoyanServices>,
        podcast_store: Arc<dyn PodcastStore>,
    ) -> Self {
        let course_podcast = Arc::new(CoursePodcastService::new(
            Arc::clone(&podcast_store),
            Arc::clone(&moyan),
        ));
        let digital_human = Arc::new(DigitalHumanService::new(config.digital_human_url.clone()));
        Self {
            config,
            moyan,
            podcast_store,
            course_podcast,
            digital_human,
        }
    }
}
