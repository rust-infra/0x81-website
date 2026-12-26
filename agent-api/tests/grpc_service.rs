use std::sync::Arc;

use agent_api::{
    RuntimeInfo, SessionManager,
    generated::agent::v1::{
        CancelRunRequest, CreateSessionRequest, GetSessionRequest, HealthRequest, RunEvent,
        RunRequest, run_event,
    },
    generated::services::{AgentClient, register_agent},
    service::AgentApi,
};
use rust_micro::{
    broker::memory::MemoryBroker,
    bytes::Bytes,
    client::Client,
    cmd::Config as MicroConfig,
    codec::CONTENT_TYPE_JSON,
    prelude::*,
    registry::{Registry, memory::MemoryRegistry},
    selector::RandomSelector,
    transport::{Transport, memory::MemoryTransport},
};
use tact_agent_api::{ModelPort, StopReason};
use tact_agent_core::test_support::{ModelScript, ScriptedModel, events, text_response};
use tact_agent_sdk::AgentBuilder;

fn runtime_info() -> RuntimeInfo {
    RuntimeInfo {
        service: "agent-api".to_owned(),
        version: "1.0.0".to_owned(),
        provider: "scripted".to_owned(),
        model: "test-model".to_owned(),
        max_turns: 8,
    }
}

async fn start_service(model: Arc<dyn ModelPort>) -> (Service, AgentClient) {
    let builder = AgentBuilder::new(model).system_prompt("test system prompt");
    let manager = SessionManager::build(builder, runtime_info()).expect("manager");
    let service = Service::builder()
        .name("agent-api")
        .version("1.0.0")
        .registry(Arc::new(MemoryRegistry::new()))
        .transport(Arc::new(MemoryTransport::new()))
        .broker(Arc::new(MemoryBroker::new()))
        .from_config(MicroConfig {
            server_address: "127.0.0.1:0".to_owned(),
            ..MicroConfig::default()
        })
        .build()
        .expect("service");
    register_agent(service.server(), Arc::new(AgentApi::new(manager))).expect("register");
    service.start().await.expect("start");
    let client = AgentClient::new(service.client().clone(), "agent-api");
    (service, client)
}

fn run_request(session_id: &str, message: &str) -> RunRequest {
    RunRequest {
        session_id: session_id.to_owned(),
        message: message.to_owned(),
        run_id: String::new(),
        max_total_turns: None,
    }
}

#[tokio::test]
async fn health_and_unary_session_roundtrip() {
    let model = ScriptedModel::new(vec![events(text_response(
        "assistant-1",
        "hello from tact",
        StopReason::EndTurn,
    ))]);
    let (service, client) = start_service(model).await;
    let ctx = Context::default();

    let health = client
        .health(&ctx, &HealthRequest {})
        .await
        .expect("health");
    assert_eq!(health.status, "ok");
    assert_eq!(health.service, "agent-api");
    assert_eq!(health.model, "test-model");
    assert_eq!(health.max_turns, 8);

    let created = client
        .create_session(
            &ctx,
            &CreateSessionRequest {
                session_id: "s1".to_owned(),
            },
        )
        .await
        .expect("create session");
    assert_eq!(created.session_id, "s1");

    let run = client
        .run(&ctx, &run_request("s1", "hi"))
        .await
        .expect("run");
    assert_eq!(run.session_id, "s1");
    assert_eq!(run.stop, "completed");
    assert_eq!(run.reply, "hello from tact");
    assert_eq!(run.turns, 1);
    assert_eq!(run.total_turns, 1);
    assert!(!run.run_id.is_empty());

    let session = client
        .get_session(
            &ctx,
            &GetSessionRequest {
                session_id: "s1".to_owned(),
            },
        )
        .await
        .expect("get session");
    assert_eq!(session.total_turns, 1);
    assert_eq!(session.message_count, 2);
    assert!(session.state_json.contains("hello from tact"));

    service.stop().await.expect("stop");
}

#[tokio::test]
async fn unary_run_generates_session_id_when_empty() {
    let model = ScriptedModel::new(vec![events(text_response(
        "assistant-1",
        "auto session",
        StopReason::EndTurn,
    ))]);
    let (service, client) = start_service(model).await;
    let ctx = Context::default();

    let run = client.run(&ctx, &run_request("", "hi")).await.expect("run");
    assert!(run.session_id.starts_with("sess_"));
    assert_eq!(run.reply, "auto session");

    service.stop().await.expect("stop");
}

#[tokio::test]
async fn stream_run_emits_events_then_result() {
    let model = ScriptedModel::new(vec![events(text_response(
        "assistant-1",
        "streamed answer",
        StopReason::EndTurn,
    ))]);
    let (service, client) = start_service(model).await;
    let ctx = Context::default();

    let mut stream = client
        .stream_run_stream(&ctx, &run_request("stream-1", "hi"))
        .await
        .expect("open stream");
    let mut kinds = Vec::new();
    let mut result = None;
    while let Some(event) = stream.recv_proto::<RunEvent>().await.expect("recv") {
        kinds.push(event.kind.clone());
        if let Some(run_event::Payload::Result(response)) = event.payload {
            result = Some(response);
        }
    }

    assert_eq!(kinds.first().map(String::as_str), Some("run_started"));
    assert!(kinds.iter().any(|kind| kind == "run_finished"));
    assert_eq!(kinds.last().map(String::as_str), Some("result"));

    let result = result.expect("terminal result");
    assert_eq!(result.session_id, "stream-1");
    assert_eq!(result.reply, "streamed answer");
    assert_eq!(result.stop, "completed");

    service.stop().await.expect("stop");
}

#[tokio::test]
async fn cancel_run_stops_active_stream() {
    let model = ScriptedModel::new(vec![ModelScript::WaitForCancel(Vec::new())]);
    let (service, client) = start_service(model).await;
    let ctx = Context::default();

    let request = RunRequest {
        session_id: "cancel-1".to_owned(),
        message: "wait".to_owned(),
        run_id: "run-cancel".to_owned(),
        max_total_turns: None,
    };
    let mut stream = client
        .stream_run_stream(&ctx, &request)
        .await
        .expect("open stream");
    let started = stream
        .recv_proto::<RunEvent>()
        .await
        .expect("recv")
        .expect("run_started event");
    assert_eq!(started.kind, "run_started");

    let cancelled = client
        .cancel_run(
            &ctx,
            &CancelRunRequest {
                session_id: "cancel-1".to_owned(),
            },
        )
        .await
        .expect("cancel");
    assert!(cancelled.cancelled);

    let mut result = None;
    while let Some(event) = stream.recv_proto::<RunEvent>().await.expect("recv") {
        if let Some(run_event::Payload::Result(response)) = event.payload {
            result = Some(response);
        }
    }
    let result = result.expect("terminal result");
    assert_eq!(result.run_id, "run-cancel");
    assert_eq!(result.stop, "cancelled");

    service.stop().await.expect("stop");
}

#[tokio::test]
async fn empty_message_and_unknown_session_are_rejected() {
    let model = ScriptedModel::new(vec![]);
    let (service, client) = start_service(model).await;
    let ctx = Context::default();

    let bad = client.run(&ctx, &run_request("s1", "   ")).await;
    assert!(bad.is_err(), "empty message must be rejected");

    let missing = client
        .get_session(
            &ctx,
            &GetSessionRequest {
                session_id: "does-not-exist".to_owned(),
            },
        )
        .await;
    assert!(missing.is_err(), "unknown session must be rejected");

    service.stop().await.expect("stop");
}

#[tokio::test]
async fn real_grpc_transport_roundtrip() {
    rust_micro::register_plugins();

    let model = ScriptedModel::new(vec![events(text_response(
        "assistant-1",
        "answer over grpc",
        StopReason::EndTurn,
    ))]);
    let builder = AgentBuilder::new(model).system_prompt("test system prompt");
    let manager = SessionManager::build(builder, runtime_info()).expect("manager");

    let registry: Arc<dyn Registry> = Arc::new(MemoryRegistry::new());
    let config = MicroConfig {
        server_address: "127.0.0.1:0".to_owned(),
        transport: "grpc".to_owned(),
        ..MicroConfig::default()
    };
    let transport: Arc<dyn Transport> = config.build_transport().expect("grpc transport");
    let service = Service::builder()
        .name("agent-api")
        .version("1.0.0")
        .registry(Arc::clone(&registry))
        .transport(Arc::clone(&transport))
        .broker(Arc::new(MemoryBroker::new()))
        .from_config(config)
        .build()
        .expect("service");
    register_agent(service.server(), Arc::new(AgentApi::new(manager))).expect("register");
    service.start().await.expect("start");

    let client = Client::new(registry, Arc::new(RandomSelector), transport);
    let agent = AgentClient::new(client, "agent-api");
    let ctx = Context::default();

    let health = agent
        .health(&ctx, &HealthRequest {})
        .await
        .expect("health over grpc");
    assert_eq!(health.status, "ok");

    let run = agent
        .run(&ctx, &run_request("grpc-1", "hi"))
        .await
        .expect("run over grpc");
    assert_eq!(run.reply, "answer over grpc");
    assert_eq!(run.stop, "completed");

    service.stop().await.expect("stop");
}

#[tokio::test]
async fn json_requests_are_decoded_and_encoded() {
    let model = ScriptedModel::new(vec![events(text_response(
        "assistant-1",
        "hello json",
        StopReason::EndTurn,
    ))]);
    let (service, _client) = start_service(model).await;
    let client = service.client().clone();
    let ctx = Context::new("json-test");

    let health_body = client
        .call_raw(
            &ctx,
            "agent-api",
            "Agent.Health",
            Bytes::from_static(b"{}"),
            CONTENT_TYPE_JSON,
        )
        .await
        .expect("health");
    let health: serde_json::Value = serde_json::from_slice(&health_body).expect("health json");
    assert_eq!(health["status"], "ok");
    assert_eq!(health["service"], "agent-api");
    assert_eq!(health["maxTurns"], 8);

    let run_body = client
        .call_raw(
            &ctx,
            "agent-api",
            "Agent.Run",
            Bytes::from_static(br#"{"sessionId":"json-1","message":"hi"}"#),
            CONTENT_TYPE_JSON,
        )
        .await
        .expect("run");
    let run: serde_json::Value = serde_json::from_slice(&run_body).expect("run json");
    assert_eq!(run["sessionId"], "json-1");
    assert_eq!(run["stop"], "completed");
    assert_eq!(run["reply"], "hello json");
    assert_eq!(run["turns"], 1);
    assert!(
        run["runId"]
            .as_str()
            .is_some_and(|value| value.starts_with("run_"))
    );

    let session_body = client
        .call_raw(
            &ctx,
            "agent-api",
            "Agent.GetSession",
            Bytes::from_static(br#"{"sessionId":"json-1"}"#),
            CONTENT_TYPE_JSON,
        )
        .await
        .expect("session");
    let session: serde_json::Value = serde_json::from_slice(&session_body).expect("session json");
    assert_eq!(session["sessionId"], "json-1");
    assert_eq!(session["totalTurns"], 1);
    assert_eq!(session["messageCount"], 2);
    assert!(
        session["stateJson"]
            .as_str()
            .is_some_and(|value| value.contains("hello json"))
    );

    service.stop().await.expect("stop");
}

#[tokio::test]
async fn invalid_json_requests_are_rejected() {
    let model = ScriptedModel::new(vec![]);
    let (service, _client) = start_service(model).await;
    let client = service.client().clone();
    let ctx = Context::new("json-invalid");

    let err = client
        .call_raw(
            &ctx,
            "agent-api",
            "Agent.Run",
            Bytes::from_static(br#"{"unknown":true}"#),
            CONTENT_TYPE_JSON,
        )
        .await
        .expect_err("unknown field");
    assert_eq!(err.code, 400);

    service.stop().await.expect("stop");
}

#[tokio::test]
async fn json_stream_emits_json_events() {
    let model = ScriptedModel::new(vec![events(text_response(
        "assistant-1",
        "streamed json",
        StopReason::EndTurn,
    ))]);
    let (service, _client) = start_service(model).await;
    let client = service.client().clone();
    let ctx = Context::new("json-stream");

    let mut stream = client
        .stream_raw(
            &ctx,
            "agent-api",
            "Agent.StreamRun",
            Bytes::from_static(br#"{"sessionId":"json-stream-1","message":"hi"}"#),
            CONTENT_TYPE_JSON,
        )
        .await
        .expect("open JSON stream");
    let mut events = Vec::new();
    while let Some(body) = stream.recv_raw().await.expect("recv") {
        events.push(serde_json::from_slice::<serde_json::Value>(&body).expect("event json"));
    }
    assert_eq!(
        events.first().and_then(|event| event["kind"].as_str()),
        Some("run_started")
    );
    assert_eq!(
        events.last().and_then(|event| event["kind"].as_str()),
        Some("result")
    );
    let result = events
        .last()
        .and_then(|event| event.get("result"))
        .expect("result payload");
    assert_eq!(result["sessionId"], "json-stream-1");
    assert_eq!(result["reply"], "streamed json");

    service.stop().await.expect("stop");
}
