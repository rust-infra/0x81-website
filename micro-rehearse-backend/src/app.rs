//! Shared application services.

use std::sync::Arc;

use crate::{
    config::Config,
    domain::{
        coach::CoachService, digital_human::DigitalHumanService, material::MaterialService,
        podcast::PodcastService, quota::QuotaService, settings::LlmSettingsService,
    },
    llm::Client,
    repository::Store,
    scenarios::Catalog,
};

pub struct App {
    pub config: Config,
    pub store: Arc<dyn Store>,
    pub catalog: Arc<Catalog>,
    pub settings: Arc<LlmSettingsService>,
    pub quota: Arc<QuotaService>,
    pub coach: Arc<CoachService>,
    pub material: Arc<MaterialService>,
    pub podcast: Arc<PodcastService>,
    pub digital_human: Arc<DigitalHumanService>,
}

impl App {
    pub fn new(config: Config, store: Arc<dyn Store>) -> Result<Self, String> {
        let catalog = Arc::new(Catalog::load()?);
        let settings = Arc::new(LlmSettingsService::new(Arc::clone(&store), &config));
        let quota = Arc::new(QuotaService::new(Arc::clone(&store)));
        let client = Client::new();
        let coach = Arc::new(CoachService::new(
            Arc::clone(&quota),
            Arc::clone(&settings),
            Arc::clone(&catalog),
            client.clone(),
        ));
        let material = Arc::new(MaterialService::new(
            Arc::clone(&quota),
            Arc::clone(&settings),
            client.clone(),
        ));
        let podcast = Arc::new(PodcastService::new(
            Arc::clone(&settings),
            client,
            Arc::clone(&store),
        ));
        let digital_human = Arc::new(DigitalHumanService::new(config.digital_human_url.clone()));
        Ok(Self {
            config,
            store,
            catalog,
            settings,
            quota,
            coach,
            material,
            podcast,
            digital_human,
        })
    }
}
