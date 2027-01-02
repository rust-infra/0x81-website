use std::sync::Arc;

use rust_micro::{Context, Result as MicroResult};

use crate::{
    app::App,
    generated::{inkspeak::v1 as pb, services::HealthServiceService},
};

#[derive(Clone)]
pub struct HealthHandler {
    pub app: Arc<App>,
}

#[rust_micro::async_trait]
impl HealthServiceService for HealthHandler {
    async fn health(
        &self,
        _ctx: Context,
        _request: pb::HealthRequest,
    ) -> MicroResult<pb::HealthResponse> {
        let database_ok = self.app.services.health.database_is_healthy().await
            && self.app.podcast_store.ping().await.is_ok();
        let database = if database_ok { "ok" } else { "unreachable" };
        Ok(pb::HealthResponse {
            status: if database_ok { "ok" } else { "degraded" }.to_owned(),
            service: self.app.config.service_name.clone(),
            version: self.app.config.service_version.clone(),
            database: database.to_owned(),
            result: None,
        })
    }
}
