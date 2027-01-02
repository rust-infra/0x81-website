use std::sync::Arc;

use chrono::{DateTime, Utc};
use rust_micro::{Context, Result as MicroResult};

use crate::{
    app::App,
    convert,
    domain::{ApiError, Locale},
    generated::{inkspeak::v1 as pb, services::VocabularyServiceService},
    handler::user_id,
};

#[derive(Clone)]
pub struct VocabularyHandler {
    pub app: Arc<App>,
}

fn parse_time(value: &str, field: &str) -> Result<DateTime<Utc>, ApiError> {
    DateTime::parse_from_rfc3339(value)
        .map(|value| value.with_timezone(&Utc))
        .map_err(|_| {
            ApiError::bad_request(
                format!("{field} must be an RFC3339 timestamp"),
                format!("{field} 必须是 RFC3339 时间"),
            )
        })
}

#[rust_micro::async_trait]
impl VocabularyServiceService for VocabularyHandler {
    async fn list_decks(
        &self,
        ctx: Context,
        _request: pb::ListDecksRequest,
    ) -> MicroResult<pb::ListDecksResponse> {
        let locale = Locale::from_ctx(&ctx);
        let user_id = user_id(&ctx)?;
        match self.app.services.vocabulary.list_decks(&user_id).await {
            Ok(decks) => Ok(pb::ListDecksResponse {
                decks: decks.into_iter().map(convert::deck_to_pb).collect(),
                result: None,
            }),
            Err(error) => Ok(pb::ListDecksResponse {
                decks: Vec::new(),
                result: Some(ApiError::from(error).to_rpc_result(locale)),
            }),
        }
    }

    async fn create_deck(
        &self,
        ctx: Context,
        request: pb::CreateDeckRequest,
    ) -> MicroResult<pb::DeckResponse> {
        let locale = Locale::from_ctx(&ctx);
        let user_id = user_id(&ctx)?;
        let request = crate::dao::CreateDeckRequest {
            name: request.name,
            description: request.description,
            color: request.color,
        };
        match self
            .app
            .services
            .vocabulary
            .create_deck(&user_id, request)
            .await
        {
            Ok(deck) => Ok(pb::DeckResponse {
                deck: Some(convert::deck_to_pb(deck)),
                result: None,
            }),
            Err(error) => Ok(pb::DeckResponse {
                deck: None,
                result: Some(ApiError::from(error).to_rpc_result(locale)),
            }),
        }
    }

    async fn update_deck(
        &self,
        ctx: Context,
        request: pb::UpdateDeckRequest,
    ) -> MicroResult<pb::DeckResponse> {
        let locale = Locale::from_ctx(&ctx);
        let user_id = user_id(&ctx)?;
        let deck_id = request.deck_id;
        let request = crate::dao::UpdateDeckRequest {
            name: request.name,
            description: request.description,
            color: request.color,
        };
        match self
            .app
            .services
            .vocabulary
            .update_deck(&user_id, &deck_id, request)
            .await
        {
            Ok(deck) => Ok(pb::DeckResponse {
                deck: Some(convert::deck_to_pb(deck)),
                result: None,
            }),
            Err(error) => Ok(pb::DeckResponse {
                deck: None,
                result: Some(ApiError::from(error).to_rpc_result(locale)),
            }),
        }
    }

    async fn delete_deck(
        &self,
        ctx: Context,
        request: pb::DeleteDeckRequest,
    ) -> MicroResult<pb::DeleteDeckResponse> {
        let locale = Locale::from_ctx(&ctx);
        let user_id = user_id(&ctx)?;
        match self
            .app
            .services
            .vocabulary
            .delete_deck(&user_id, &request.deck_id)
            .await
        {
            Ok(()) => Ok(pb::DeleteDeckResponse { result: None }),
            Err(error) => Ok(pb::DeleteDeckResponse {
                result: Some(ApiError::from(error).to_rpc_result(locale)),
            }),
        }
    }

    async fn list_cards(
        &self,
        ctx: Context,
        request: pb::ListCardsRequest,
    ) -> MicroResult<pb::ListCardsResponse> {
        let locale = Locale::from_ctx(&ctx);
        let user_id = user_id(&ctx)?;
        match self
            .app
            .services
            .vocabulary
            .list_cards(&user_id, &request.deck_id)
            .await
        {
            Ok(cards) => Ok(pb::ListCardsResponse {
                cards: cards.into_iter().map(convert::card_to_pb).collect(),
                result: None,
            }),
            Err(error) => Ok(pb::ListCardsResponse {
                cards: Vec::new(),
                result: Some(ApiError::from(error).to_rpc_result(locale)),
            }),
        }
    }

    async fn create_card(
        &self,
        ctx: Context,
        request: pb::CreateCardRequest,
    ) -> MicroResult<pb::CardResponse> {
        let locale = Locale::from_ctx(&ctx);
        let user_id = user_id(&ctx)?;
        let deck_id = request.deck_id;
        let request = crate::dao::CreateCardRequest {
            front: request.front,
            back: request.back,
            pronunciation: request.pronunciation,
            tags: (!request.tags.is_empty()).then_some(request.tags),
            examples: (!request.examples.is_empty()).then(|| {
                request
                    .examples
                    .into_iter()
                    .map(convert::example_from_pb)
                    .collect()
            }),
        };
        match self
            .app
            .services
            .vocabulary
            .create_card(&user_id, &deck_id, request)
            .await
        {
            Ok(card) => Ok(pb::CardResponse {
                card: Some(convert::card_to_pb(card)),
                result: None,
            }),
            Err(error) => Ok(pb::CardResponse {
                card: None,
                result: Some(ApiError::from(error).to_rpc_result(locale)),
            }),
        }
    }

    async fn update_card(
        &self,
        ctx: Context,
        request: pb::UpdateCardRequest,
    ) -> MicroResult<pb::CardResponse> {
        let locale = Locale::from_ctx(&ctx);
        let user_id = user_id(&ctx)?;
        let card_id = request.card_id;
        let pronunciation = if request.clear_pronunciation {
            Some(String::new())
        } else {
            request.pronunciation
        };
        let request = crate::dao::UpdateCardRequest {
            front: request.front,
            back: request.back,
            pronunciation,
            tags: request.tags.map(|list| list.items),
            examples: request.examples.map(|list| {
                list.items
                    .into_iter()
                    .map(convert::example_from_pb)
                    .collect()
            }),
        };
        match self
            .app
            .services
            .vocabulary
            .update_card(&user_id, &card_id, request)
            .await
        {
            Ok(card) => Ok(pb::CardResponse {
                card: Some(convert::card_to_pb(card)),
                result: None,
            }),
            Err(error) => Ok(pb::CardResponse {
                card: None,
                result: Some(ApiError::from(error).to_rpc_result(locale)),
            }),
        }
    }

    async fn delete_card(
        &self,
        ctx: Context,
        request: pb::DeleteCardRequest,
    ) -> MicroResult<pb::DeleteCardResponse> {
        let locale = Locale::from_ctx(&ctx);
        let user_id = user_id(&ctx)?;
        match self
            .app
            .services
            .vocabulary
            .delete_card(&user_id, &request.card_id)
            .await
        {
            Ok(()) => Ok(pb::DeleteCardResponse { result: None }),
            Err(error) => Ok(pb::DeleteCardResponse {
                result: Some(ApiError::from(error).to_rpc_result(locale)),
            }),
        }
    }

    async fn list_study_cards(
        &self,
        ctx: Context,
        request: pb::ListStudyCardsRequest,
    ) -> MicroResult<pb::ListStudyCardsResponse> {
        let locale = Locale::from_ctx(&ctx);
        let user_id = user_id(&ctx)?;
        match self
            .app
            .services
            .vocabulary
            .list_study_cards(&user_id, &request.deck_id)
            .await
        {
            Ok(cards) => Ok(pb::ListStudyCardsResponse {
                cards: cards.into_iter().map(convert::study_card_to_pb).collect(),
                result: None,
            }),
            Err(error) => Ok(pb::ListStudyCardsResponse {
                cards: Vec::new(),
                result: Some(ApiError::from(error).to_rpc_result(locale)),
            }),
        }
    }

    async fn get_study_queue(
        &self,
        ctx: Context,
        _request: pb::GetStudyQueueRequest,
    ) -> MicroResult<pb::GetStudyQueueResponse> {
        let locale = Locale::from_ctx(&ctx);
        let user_id = user_id(&ctx)?;
        match self.app.services.vocabulary.study_queue(&user_id).await {
            Ok(queue) => Ok(pb::GetStudyQueueResponse {
                queue: Some(convert::study_queue_to_pb(queue)),
                result: None,
            }),
            Err(error) => Ok(pb::GetStudyQueueResponse {
                queue: None,
                result: Some(ApiError::from(error).to_rpc_result(locale)),
            }),
        }
    }

    async fn upsert_card_progress(
        &self,
        ctx: Context,
        request: pb::UpsertCardProgressRequest,
    ) -> MicroResult<pb::CardProgressResponse> {
        let locale = Locale::from_ctx(&ctx);
        let user_id = user_id(&ctx)?;
        let due_date = match parse_time(&request.due_date, "due_date") {
            Ok(value) => value,
            Err(error) => {
                return Ok(pb::CardProgressResponse {
                    progress: None,
                    result: Some(error.to_rpc_result(locale)),
                });
            }
        };
        let last_reviewed_at = match request.last_reviewed_at.as_deref() {
            Some(value) if !value.trim().is_empty() => {
                match parse_time(value, "last_reviewed_at") {
                    Ok(value) => Some(value),
                    Err(error) => {
                        return Ok(pb::CardProgressResponse {
                            progress: None,
                            result: Some(error.to_rpc_result(locale)),
                        });
                    }
                }
            }
            _ => None,
        };
        let card_id = request.card_id;
        let request = crate::dao::UpsertCardProgressRequest {
            srs_status: request.srs_status,
            interval: request.interval,
            repetitions: request.repetitions,
            ease_factor: request.ease_factor,
            due_date,
            last_reviewed_at,
        };
        match self
            .app
            .services
            .vocabulary
            .upsert_progress(&user_id, &card_id, request)
            .await
        {
            Ok(progress) => Ok(pb::CardProgressResponse {
                progress: Some(convert::progress_to_pb(progress)),
                result: None,
            }),
            Err(error) => Ok(pb::CardProgressResponse {
                progress: None,
                result: Some(ApiError::from(error).to_rpc_result(locale)),
            }),
        }
    }

    async fn create_review_log(
        &self,
        ctx: Context,
        request: pb::CreateReviewLogRequest,
    ) -> MicroResult<pb::CreateReviewLogResponse> {
        let locale = Locale::from_ctx(&ctx);
        let user_id = user_id(&ctx)?;
        let request = crate::dao::CreateReviewLogRequest {
            card_id: request.card_id,
            deck_id: request.deck_id,
            rating: request.rating,
            time_ms: request.time_ms,
            reviewed_at: None,
        };
        match self
            .app
            .services
            .vocabulary
            .create_review_log(&user_id, request)
            .await
        {
            Ok(log) => Ok(pb::CreateReviewLogResponse {
                review_log: Some(convert::review_log_to_pb(log)),
                result: None,
            }),
            Err(error) => Ok(pb::CreateReviewLogResponse {
                review_log: None,
                result: Some(ApiError::from(error).to_rpc_result(locale)),
            }),
        }
    }

    async fn get_daily_trend(
        &self,
        ctx: Context,
        request: pb::GetDailyTrendRequest,
    ) -> MicroResult<pb::GetDailyTrendResponse> {
        let locale = Locale::from_ctx(&ctx);
        let user_id = user_id(&ctx)?;
        let days = if request.days <= 0 {
            7
        } else {
            request.days.clamp(1, 30)
        };
        match self
            .app
            .services
            .vocabulary
            .daily_trend(&user_id, days)
            .await
        {
            Ok(points) => Ok(pb::GetDailyTrendResponse {
                points: points.into_iter().map(convert::daily_trend_to_pb).collect(),
                result: None,
            }),
            Err(error) => Ok(pb::GetDailyTrendResponse {
                points: Vec::new(),
                result: Some(ApiError::from(error).to_rpc_result(locale)),
            }),
        }
    }
}
