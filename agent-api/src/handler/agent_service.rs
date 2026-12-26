//! `agent.v1.AgentService` handler: maps each RPC method to the domain.

use std::sync::Arc;

use rust_micro::{Context, Result as MicroResult, server::Stream};
use tact_agent_api::RunOutcome;
use tokio::sync::broadcast::error::RecvError;

use crate::{
    domain::{AppError, EventEnvelope, SessionManager, not_found},
    generated::{
        agent::v1::{
            CancelRunRequest, CancelRunResponse, CompactSessionRequest, CompactSessionResponse,
            CreateSessionRequest, CreateSessionResponse, GetSessionRequest, GetSessionResponse,
            HealthRequest, HealthResponse, RunEvent, RunRequest, RunResponse, run_event,
        },
        services::{AgentServiceService, register_agent_service},
    },
};

pub use crate::generated::services::AgentServiceClient;

/// Service name used in error envelopes.
const SERVICE_ID: &str = "agent-api";

/// `agent.v1.AgentService` handler backed by [`SessionManager`].
#[derive(Clone)]
pub struct AgentServiceHandler {
    service: Arc<SessionManager>,
}

/// Registers `AgentService` on a rust-micro server.
///
/// # Errors
/// Fails when the generated handlers cannot be registered.
pub fn register(
    server: &rust_micro::server::Server,
    service: Arc<SessionManager>,
) -> MicroResult<()> {
    register_agent_service(server, Arc::new(AgentServiceHandler { service }))
}

#[rust_micro::async_trait]
impl AgentServiceService for AgentServiceHandler {
    async fn health(&self, _ctx: Context, _request: HealthRequest) -> MicroResult<HealthResponse> {
        let info = self.service.info();
        Ok(HealthResponse {
            status: "ok".to_owned(),
            service: info.service.clone(),
            version: info.version.clone(),
            provider: info.provider.clone(),
            model: info.model.clone(),
            max_turns: info.max_turns,
            result: None,
        })
    }

    async fn create_session(
        &self,
        _ctx: Context,
        request: CreateSessionRequest,
    ) -> MicroResult<CreateSessionResponse> {
        Ok(CreateSessionResponse {
            session_id: self
                .service
                .ensure_session(Some(request.session_id.as_str())),
            result: None,
        })
    }

    async fn get_session(
        &self,
        _ctx: Context,
        request: GetSessionRequest,
    ) -> MicroResult<GetSessionResponse> {
        let Some(entry) = self.service.get_session(&request.session_id) else {
            return Ok(GetSessionResponse {
                result: Some(not_found(&request.session_id).to_rpc_result()),
                ..Default::default()
            });
        };
        let session = entry.session.lock().await;
        let state = session.state();
        let state_json = match serde_json::to_string(state) {
            Ok(state_json) => state_json,
            Err(error) => {
                return Ok(GetSessionResponse {
                    result: Some(AppError::internal(error).to_rpc_result()),
                    ..Default::default()
                });
            }
        };
        Ok(GetSessionResponse {
            session_id: entry.id.clone(),
            total_turns: state.total_turns,
            message_count: state.transcript.len() as u32,
            state_json,
            result: None,
        })
    }

    async fn run(&self, _ctx: Context, request: RunRequest) -> MicroResult<RunResponse> {
        match self
            .service
            .run(
                &request.session_id,
                request.message,
                Some(request.run_id),
                request.max_total_turns,
            )
            .await
        {
            Ok((session_id, run_id, outcome, reply)) => {
                Ok(to_run_response(&session_id, &run_id, &outcome, &reply))
            }
            Err(error) => Ok(RunResponse {
                result: Some(error.to_rpc_result()),
                ..Default::default()
            }),
        }
    }

    async fn stream_run(
        &self,
        _ctx: Context,
        request: RunRequest,
        stream: &mut Stream,
    ) -> MicroResult<()> {
        let RunRequest {
            session_id: requested_session_id,
            message,
            run_id: requested_run_id,
            max_total_turns,
        } = request;
        let handle = match self.service.start_run(
            &requested_session_id,
            message,
            Some(requested_run_id.clone()),
            max_total_turns,
        ) {
            Ok(handle) => handle,
            Err(error) => {
                send_run_result(
                    stream,
                    error_response(&requested_session_id, &requested_run_id, &error),
                )
                .await?;
                return Ok(());
            }
        };
        let session_id = handle.session_id.clone();
        let run_id = handle.run_id.clone();
        let entry = handle.entry.clone();
        let mut events = handle.events;
        let mut done = handle.done;

        loop {
            tokio::select! {
                biased;
                result = &mut done => {
                    // The kernel emits its terminal event before the run task
                    // completes, so drain whatever is still buffered first.
                    while let Ok(envelope) = events.try_recv() {
                        if envelope.session_id == session_id && envelope.run_id == run_id {
                            send_agent_event(stream, &envelope).await?;
                        }
                    }
                    let response = match result {
                        Ok(Ok(outcome)) => {
                            let reply = self.service.last_final_text(&entry).await;
                            to_run_response(&session_id, &run_id, &outcome, &reply)
                        }
                        Ok(Err(error)) => {
                            error_response(&session_id, &run_id, &AppError::from_kernel(error))
                        }
                        Err(_) => error_response(
                            &session_id,
                            &run_id,
                            &AppError::internal(std::io::Error::other(
                                "run task ended without a result",
                            )),
                        ),
                    };
                    send_run_result(stream, response).await?;
                    break;
                }
                envelope = events.recv() => {
                    match envelope {
                        Ok(envelope)
                            if envelope.session_id == session_id && envelope.run_id == run_id =>
                        {
                            send_agent_event(stream, &envelope).await?;
                        }
                        Ok(_) => {}
                        Err(RecvError::Lagged(skipped)) => {
                            tracing::warn!(
                                skipped,
                                session_id = %session_id,
                                run_id = %run_id,
                                "agent event subscriber lagged; some progress events were dropped"
                            );
                        }
                        Err(RecvError::Closed) => break,
                    }
                }
            }
        }
        Ok(())
    }

    async fn cancel_run(
        &self,
        _ctx: Context,
        request: CancelRunRequest,
    ) -> MicroResult<CancelRunResponse> {
        let Some(cancelled) = self.service.cancel(&request.session_id) else {
            return Ok(CancelRunResponse {
                result: Some(not_found(&request.session_id).to_rpc_result()),
                ..Default::default()
            });
        };
        Ok(CancelRunResponse {
            cancelled,
            result: None,
        })
    }

    async fn compact_session(
        &self,
        _ctx: Context,
        request: CompactSessionRequest,
    ) -> MicroResult<CompactSessionResponse> {
        let (session_id, outcome) = match self
            .service
            .compact_session(&request.session_id, &request.focus)
            .await
        {
            Ok(value) => value,
            Err(error) => {
                return Ok(CompactSessionResponse {
                    result: Some(error.to_rpc_result()),
                    ..Default::default()
                });
            }
        };
        let outcome_json = match serde_json::to_string(&outcome) {
            Ok(outcome_json) => outcome_json,
            Err(error) => {
                return Ok(CompactSessionResponse {
                    result: Some(AppError::internal(error).to_rpc_result()),
                    ..Default::default()
                });
            }
        };
        Ok(CompactSessionResponse {
            session_id,
            outcome_json,
            result: None,
        })
    }
}

async fn send_agent_event(stream: &mut Stream, envelope: &EventEnvelope) -> MicroResult<()> {
    let value = serde_json::to_value(&envelope.event)
        .map_err(|error| AppError::internal(error).to_micro_error(SERVICE_ID))?;
    let kind = value
        .get("event")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("event")
        .to_owned();
    let event_json = serde_json::to_string(&value)
        .map_err(|error| AppError::internal(error).to_micro_error(SERVICE_ID))?;
    stream
        .send_proto(&RunEvent {
            session_id: envelope.session_id.clone(),
            run_id: envelope.run_id.clone(),
            kind,
            payload: Some(run_event::Payload::EventJson(event_json)),
        })
        .await
}

async fn send_run_result(stream: &mut Stream, response: RunResponse) -> MicroResult<()> {
    stream
        .send_proto(&RunEvent {
            session_id: response.session_id.clone(),
            run_id: response.run_id.clone(),
            kind: "result".to_owned(),
            payload: Some(run_event::Payload::Result(response)),
        })
        .await
}

fn error_response(session_id: &str, run_id: &str, error: &AppError) -> RunResponse {
    RunResponse {
        session_id: session_id.to_owned(),
        run_id: run_id.to_owned(),
        result: Some(error.to_rpc_result()),
        ..Default::default()
    }
}

fn to_run_response(
    session_id: &str,
    run_id: &str,
    outcome: &RunOutcome,
    reply: &str,
) -> RunResponse {
    let stop = serde_json::to_value(&outcome.stop)
        .ok()
        .and_then(|value| {
            value
                .get("kind")
                .and_then(serde_json::Value::as_str)
                .map(ToOwned::to_owned)
        })
        .unwrap_or_else(|| "unknown".to_owned());
    let outcome_json = serde_json::to_string(outcome).unwrap_or_default();
    RunResponse {
        session_id: session_id.to_owned(),
        run_id: run_id.to_owned(),
        stop,
        reply: reply.to_owned(),
        turns: outcome.turns,
        total_turns: outcome.total_turns,
        tool_calls: outcome.tool_calls,
        outcome_json,
        result: None,
    }
}
