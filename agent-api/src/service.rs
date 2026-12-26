//! `agent.v1.Agent` implementation registered on a rust-micro server.

use std::sync::Arc;

use rust_micro::{Context, Error, Result, server::Stream};
use tact_agent_api::{CompactionRequest, RunOutcome};
use tact_agent_sdk::KernelError;
use tokio::sync::broadcast::error::RecvError;

use crate::generated::agent::v1::{
    CancelRunRequest, CancelRunResponse, CompactSessionRequest, CompactSessionResponse,
    CreateSessionRequest, CreateSessionResponse, GetSessionRequest, GetSessionResponse,
    HealthRequest, HealthResponse, RunEvent, RunRequest, RunResponse, run_event,
};
use crate::generated::services::AgentService;
use crate::manager::{EventEnvelope, SessionManager};

/// Service name used in error envelopes.
const SERVICE_ID: &str = "agent-api";

/// `agent.v1.Agent` implementation backed by [`SessionManager`].
pub struct AgentApi {
    manager: Arc<SessionManager>,
}

impl AgentApi {
    /// Wraps a session manager.
    #[must_use]
    pub fn new(manager: Arc<SessionManager>) -> Self {
        Self { manager }
    }

    /// The underlying session manager.
    #[must_use]
    pub fn manager(&self) -> &Arc<SessionManager> {
        &self.manager
    }
}

#[rust_micro::async_trait]
impl AgentService for AgentApi {
    async fn health(&self, _ctx: Context, _request: HealthRequest) -> Result<HealthResponse> {
        let info = self.manager.info();
        Ok(HealthResponse {
            status: "ok".to_owned(),
            service: info.service.clone(),
            version: info.version.clone(),
            provider: info.provider.clone(),
            model: info.model.clone(),
            max_turns: info.max_turns,
        })
    }

    async fn create_session(
        &self,
        _ctx: Context,
        request: CreateSessionRequest,
    ) -> Result<CreateSessionResponse> {
        let session_id = self
            .manager
            .ensure_session(Some(request.session_id.as_str()));
        Ok(CreateSessionResponse { session_id })
    }

    async fn get_session(
        &self,
        _ctx: Context,
        request: GetSessionRequest,
    ) -> Result<GetSessionResponse> {
        let entry = self
            .manager
            .get_session(&request.session_id)
            .ok_or_else(|| not_found(&request.session_id))?;
        let session = entry.session.lock().await;
        let state = session.state();
        let state_json = serde_json::to_string(state)
            .map_err(|err| Error::internal_server_error(SERVICE_ID, err.to_string()))?;
        Ok(GetSessionResponse {
            session_id: entry.id.clone(),
            total_turns: state.total_turns,
            message_count: state.transcript.len() as u32,
            state_json,
        })
    }

    async fn run(&self, _ctx: Context, request: RunRequest) -> Result<RunResponse> {
        ensure_message(&request.message)?;
        let (session_id, run_id, outcome, reply) = self
            .manager
            .run(
                &request.session_id,
                request.message,
                Some(request.run_id),
                request.max_total_turns,
            )
            .await
            .map_err(map_kernel_error)?;
        Ok(to_run_response(&session_id, &run_id, &outcome, &reply))
    }

    async fn stream_run(
        &self,
        _ctx: Context,
        request: RunRequest,
        stream: &mut Stream,
    ) -> Result<()> {
        ensure_message(&request.message)?;
        let handle = self.manager.start_run(
            &request.session_id,
            request.message,
            Some(request.run_id),
            request.max_total_turns,
        );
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
                    let outcome = match result {
                        Ok(Ok(outcome)) => outcome,
                        Ok(Err(err)) => return Err(map_kernel_error(err)),
                        Err(_) => {
                            return Err(Error::internal_server_error(
                                SERVICE_ID,
                                "run task ended without a result",
                            ));
                        }
                    };
                    let reply = self.manager.last_final_text(&entry).await;
                    let response = to_run_response(&session_id, &run_id, &outcome, &reply);
                    stream
                        .send_proto(&RunEvent {
                            session_id: session_id.clone(),
                            run_id: run_id.clone(),
                            kind: "result".to_owned(),
                            payload: Some(run_event::Payload::Result(response)),
                        })
                        .await?;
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
    ) -> Result<CancelRunResponse> {
        let cancelled = self
            .manager
            .cancel(&request.session_id)
            .ok_or_else(|| not_found(&request.session_id))?;
        Ok(CancelRunResponse { cancelled })
    }

    async fn compact_session(
        &self,
        _ctx: Context,
        request: CompactSessionRequest,
    ) -> Result<CompactSessionResponse> {
        let entry = self
            .manager
            .get_session(&request.session_id)
            .ok_or_else(|| not_found(&request.session_id))?;
        let focus = {
            let focus = request.focus.trim();
            if focus.is_empty() {
                None
            } else {
                Some(focus.to_owned())
            }
        };
        let mut session = entry.session.lock().await;
        let outcome = session
            .compact(CompactionRequest::Manual { focus })
            .await
            .map_err(map_kernel_error)?;
        let outcome_json = serde_json::to_string(&outcome)
            .map_err(|err| Error::internal_server_error(SERVICE_ID, err.to_string()))?;
        Ok(CompactSessionResponse {
            session_id: entry.id.clone(),
            outcome_json,
        })
    }
}

async fn send_agent_event(stream: &mut Stream, envelope: &EventEnvelope) -> Result<()> {
    let value = serde_json::to_value(&envelope.event)
        .map_err(|err| Error::internal_server_error(SERVICE_ID, err.to_string()))?;
    let kind = value
        .get("event")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("event")
        .to_owned();
    let event_json = serde_json::to_string(&value)
        .map_err(|err| Error::internal_server_error(SERVICE_ID, err.to_string()))?;
    stream
        .send_proto(&RunEvent {
            session_id: envelope.session_id.clone(),
            run_id: envelope.run_id.clone(),
            kind,
            payload: Some(run_event::Payload::EventJson(event_json)),
        })
        .await
}

fn ensure_message(message: &str) -> Result<()> {
    if message.trim().is_empty() {
        return Err(Error::bad_request(SERVICE_ID, "message must not be empty"));
    }
    Ok(())
}

fn not_found(session_id: &str) -> Error {
    Error::not_found(
        SERVICE_ID,
        format!("session {:?} not found", session_id.trim()),
    )
}

fn map_kernel_error(error: KernelError) -> Error {
    match error {
        KernelError::Cancelled => Error::conflict(SERVICE_ID, "run cancelled"),
        KernelError::Model(_) => Error::service_unavailable(SERVICE_ID, error.to_string()),
        _ => Error::internal_server_error(SERVICE_ID, error.to_string()),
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
    }
}
