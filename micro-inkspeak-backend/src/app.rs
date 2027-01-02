//! Shared application services.

use std::sync::Arc;

use crate::{
    config::Config,
    dao::PodcastStore,
    domain::{CoursePodcastService, Services, digital_human::DigitalHumanService},
};

pub struct App {
    pub config: Config,
    pub services: Arc<Services>,
    pub podcast_store: Arc<dyn PodcastStore>,
    pub course_podcast: Arc<CoursePodcastService>,
    pub digital_human: Arc<DigitalHumanService>,
}

impl App {
    pub fn new(
        config: Config,
        services: Arc<Services>,
        podcast_store: Arc<dyn PodcastStore>,
    ) -> Self {
        let course_podcast = Arc::new(CoursePodcastService::new(
            Arc::clone(&podcast_store),
            Arc::clone(&services),
        ));
        let digital_human = Arc::new(DigitalHumanService::new(config.digital_human_url.clone()));
        Self {
            config,
            services,
            podcast_store,
            course_podcast,
            digital_human,
        }
    }
}
