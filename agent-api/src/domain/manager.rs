//! Session ownership, event fan-out, and Tact agent lifecycle.

use std::{collections::BTreeMap, sync::Arc};

use tact_agent_api::{
    AgentEvent, AgentMessage, AgentRole, CompactionOutcome, CompactionRequest, EventDelivery,
    EventPort, MessageOrigin, RunContext, RunId, RunOutcome,
};
use tact_agent_sdk::{
    Agent, AgentBuildError, AgentBuilder, AgentSession, KernelError, SessionControl,
};
use tokio::sync::{Mutex, broadcast, oneshot};
use uuid::Uuid;

use crate::dao::SessionDao;

use super::errors::AppError;

/// Capacity of the in-process event fan-out buffer.
const EVENT_CHANNEL_CAPACITY: usize = 1024;

/// Static facts about the running service, reported by `Health`.
#[derive(Debug, Clone)]
pub struct RuntimeInfo {
    /// Registered service name.
    pub service: String,
    /// Registered service version.
    pub version: String,
    /// Configured model provider selector.
    pub provider: String,
    /// Configured model id.
    pub model: String,
    /// Default per-session turn budget.
    pub max_turns: u32,
}

/// One live session and its cancellation handle.
pub struct SessionEntry {
    /// Logical session id.
    pub id: String,
    /// The kernel session; serialized because one activation owns it at a time.
    pub session: Mutex<AgentSession>,
    /// Cancellation handle usable without taking the session lock.
    pub control: SessionControl,
}

/// One kernel event tagged with its session and run identity.
#[derive(Debug, Clone)]
pub struct EventEnvelope {
    /// Session that produced the event.
    pub session_id: String,
    /// Activation that produced the event.
    pub run_id: String,
    /// The kernel event itself.
    pub event: AgentEvent,
}

/// Handle returned by [`SessionManager::start_run`] for streaming callers.
pub struct RunHandle {
    /// Session id (generated when the request left it empty).
    pub session_id: String,
    /// Run id assigned to this activation.
    pub run_id: String,
    /// Session entry, for reading the final reply after completion.
    pub entry: Arc<SessionEntry>,
    /// Broadcast receiver subscribed before the run started.
    pub events: broadcast::Receiver<EventEnvelope>,
    /// Resolves with the kernel outcome once the run finishes.
    pub done: oneshot::Receiver<Result<RunOutcome, KernelError>>,
}

/// Owns the reusable Tact agent and every live session.
pub struct SessionManager {
    agent: Agent,
    events: broadcast::Sender<EventEnvelope>,
    sessions: SessionDao,
    info: RuntimeInfo,
}

impl SessionManager {
    /// Builds the agent with a broadcast [`EventPort`] and returns the manager.
    ///
    /// # Errors
    /// Fails when the supplied builder cannot construct an agent.
    pub fn build(builder: AgentBuilder, info: RuntimeInfo) -> Result<Arc<Self>, AgentBuildError> {
        let (events, _) = broadcast::channel(EVENT_CHANNEL_CAPACITY);
        let port = Arc::new(BroadcastEventPort { tx: events.clone() });
        let agent = builder.events(port).build()?;
        Ok(Arc::new(Self {
            agent,
            events,
            sessions: SessionDao::new(),
            info,
        }))
    }

    /// Static runtime facts reported by `Health`.
    #[must_use]
    pub fn info(&self) -> &RuntimeInfo {
        &self.info
    }

    /// Creates a session (or returns the existing one for an explicit id).
    ///
    /// An empty id generates `sess_<uuid>`.
    pub fn ensure_session(&self, requested: Option<&str>) -> String {
        let (session_id, _) = self.entry_or_create(requested.unwrap_or_default());
        session_id
    }

    /// Looks up an existing session without creating one.
    #[must_use]
    pub fn get_session(&self, session_id: &str) -> Option<Arc<SessionEntry>> {
        let session_id = session_id.trim();
        if session_id.is_empty() {
            return None;
        }
        self.sessions.get(session_id)
    }

    /// Cancels the active run of a session, if any.
    ///
    /// Returns `None` when the session does not exist, `Some(false)` when the
    /// session is idle, and `Some(true)` when an active run was cancelled.
    #[must_use]
    pub fn cancel(&self, session_id: &str) -> Option<bool> {
        let entry = self.get_session(session_id)?;
        entry.control.cancel();
        Some(entry.control.is_cancelled())
    }

    /// Runs one unary activation and returns the final reply text.
    ///
    /// # Errors
    /// Fails on a blank message or when the kernel activation fails.
    pub async fn run(
        &self,
        session_id: &str,
        message: String,
        run_id: Option<String>,
        max_total_turns: Option<u32>,
    ) -> Result<(String, String, RunOutcome, String), AppError> {
        ensure_message(&message)?;
        let (session_id, entry) = self.entry_or_create(session_id);
        let run_id = resolve_run_id(run_id);
        let input = AgentMessage::text(AgentRole::User, MessageOrigin::User, message);
        let mut session = entry.session.lock().await;
        let outcome = session
            .run_with(run_id.clone(), vec![input], max_total_turns)
            .await
            .map_err(AppError::from_kernel)?;
        let reply = session
            .last_final_message()
            .map(|message| message.text_content())
            .unwrap_or_default();
        Ok((session_id, run_id.as_str().to_owned(), outcome, reply))
    }

    /// Starts one activation in the background for a streaming caller.
    ///
    /// # Errors
    /// Fails on a blank message.
    pub fn start_run(
        &self,
        session_id: &str,
        message: String,
        run_id: Option<String>,
        max_total_turns: Option<u32>,
    ) -> Result<RunHandle, AppError> {
        ensure_message(&message)?;
        let (session_id, entry) = self.entry_or_create(session_id);
        let run_id = resolve_run_id(run_id);
        let events = self.events.subscribe();
        let (done_tx, done) = oneshot::channel();
        let input = AgentMessage::text(AgentRole::User, MessageOrigin::User, message);
        let task_entry = Arc::clone(&entry);
        let task_run_id = run_id.clone();
        tokio::spawn(async move {
            let result = {
                let mut session = task_entry.session.lock().await;
                session
                    .run_with(task_run_id, vec![input], max_total_turns)
                    .await
            };
            let _ = done_tx.send(result);
        });
        Ok(RunHandle {
            session_id,
            run_id: run_id.as_str().to_owned(),
            entry,
            events,
            done,
        })
    }

    /// Reads the final answer text of the latest turn.
    pub async fn last_final_text(&self, entry: &Arc<SessionEntry>) -> String {
        let session = entry.session.lock().await;
        session
            .last_final_message()
            .map(|message| message.text_content())
            .unwrap_or_default()
    }

    /// Compacts a session's context and returns its id and outcome.
    ///
    /// # Errors
    /// Fails when the session does not exist or compaction fails.
    pub async fn compact_session(
        &self,
        session_id: &str,
        focus: &str,
    ) -> Result<(String, CompactionOutcome), AppError> {
        let entry = self
            .get_session(session_id)
            .ok_or_else(|| not_found(session_id))?;
        let focus = {
            let focus = focus.trim();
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
            .map_err(AppError::from_kernel)?;
        Ok((entry.id.clone(), outcome))
    }

    fn entry_or_create(&self, session_id: &str) -> (String, Arc<SessionEntry>) {
        let id = {
            let trimmed = session_id.trim();
            if trimmed.is_empty() {
                format!("sess_{}", Uuid::new_v4())
            } else {
                trimmed.to_owned()
            }
        };
        let agent = &self.agent;
        let entry = self.sessions.get_or_insert_with(id.clone(), |id| {
            let session = agent.session(id.to_owned());
            let control = session.control();
            Arc::new(SessionEntry {
                id: id.to_owned(),
                session: Mutex::new(session),
                control,
            })
        });
        (id, entry)
    }
}

/// Builds the not-found error for a missing session.
#[must_use]
pub fn not_found(session_id: &str) -> AppError {
    AppError::not_found(format!("session {:?} not found", session_id.trim()))
}

fn ensure_message(message: &str) -> Result<(), AppError> {
    if message.trim().is_empty() {
        let mut fields = BTreeMap::new();
        fields.insert("message".to_owned(), "must not be empty".to_owned());
        return Err(AppError::validation(fields));
    }
    Ok(())
}

struct BroadcastEventPort {
    tx: broadcast::Sender<EventEnvelope>,
}

impl EventPort for BroadcastEventPort {
    fn emit(&self, _event: AgentEvent) {}

    fn emit_with_context(&self, context: &RunContext, event: AgentEvent, _delivery: EventDelivery) {
        let _ = self.tx.send(EventEnvelope {
            session_id: context.session.as_str().to_owned(),
            run_id: context.run_id.as_str().to_owned(),
            event,
        });
    }

    fn emit_shared_with_context(
        &self,
        context: &RunContext,
        event: Arc<AgentEvent>,
        delivery: EventDelivery,
    ) {
        self.emit_with_context(context, (*event).clone(), delivery);
    }
}

fn resolve_run_id(run_id: Option<String>) -> RunId {
    match run_id
        .map(|run_id| run_id.trim().to_owned())
        .filter(|run_id| !run_id.is_empty())
    {
        Some(run_id) => RunId::new(run_id),
        None => RunId::new(format!("run_{}", Uuid::new_v4())),
    }
}
