//! Agent gRPC (rust-micro proto RPC) coverage.

use std::sync::Arc;

use agent_api::{
    AppError, ErrorCode, RuntimeInfo, SessionManager, check,
    handler::{
        AgentServiceClient, agent_service,
        pb::{
            CancelRunRequest, CreateSessionRequest, GetSessionRequest, HealthRequest, RunEvent,
            RunRequest, run_event,
        },
    },
};
use rust_micro::{
    broker::memory::MemoryBroker,
    bytes::Bytes,
    client::{Client, Options as ClientOptions},
    cmd::Config as MicroConfig,
    codec::{CONTENT_TYPE_JSON, CONTENT_TYPE_PROTO},
    prelude::*,
    registry::{Registry, memory::MemoryRegistry},
    selector::RandomSelector,
    transport::{Transport, memory::MemoryTransport},
};
use tact_agent_api::{ModelError, ModelErrorKind, ModelPort, StopReason};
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

async fn start_service(model: Arc<dyn ModelPort>) -> (Service, AgentServiceClient) {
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
    agent_service::register(service.server(), manager).expect("register");
    service.start().await.expect("start");
    let client = AgentServiceClient::new(service.client().clone(), "agent-api");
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

    let health = check(client.health(&ctx, &HealthRequest {}).await).expect("health");
    assert_eq!(health.status, "ok");
    assert_eq!(health.service, "agent-api");
    assert_eq!(health.model, "test-model");
    assert_eq!(health.max_turns, 8);
    assert!(health.result.is_none());

    let created = check(
        client
            .create_session(
                &ctx,
                &CreateSessionRequest {
                    session_id: "s1".to_owned(),
                },
            )
            .await,
    )
    .expect("create session");
    assert_eq!(created.session_id, "s1");

    let run = check(client.run(&ctx, &run_request("s1", "hi")).await).expect("run");
    assert_eq!(run.session_id, "s1");
    assert_eq!(run.stop, "completed");
    assert_eq!(run.reply, "hello from tact");
    assert_eq!(run.turns, 1);
    assert_eq!(run.total_turns, 1);
    assert!(!run.run_id.is_empty());

    let session = check(
        client
            .get_session(
                &ctx,
                &GetSessionRequest {
                    session_id: "s1".to_owned(),
                },
            )
            .await,
    )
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

    let run = check(client.run(&ctx, &run_request("", "hi")).await).expect("run");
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
    assert!(result.result.is_none());

    service.stop().await.expect("stop");
}

#[tokio::test]
async fn stream_run_validation_errors_use_terminal_result() {
    let model = ScriptedModel::new(vec![]);
    let (service, client) = start_service(model).await;
    let ctx = Context::default();

    let mut stream = client
        .stream_run_stream(&ctx, &run_request("stream-error", "   "))
        .await
        .expect("open stream");
    let event = stream
        .recv_proto::<RunEvent>()
        .await
        .expect("recv")
        .expect("terminal result");
    assert_eq!(event.kind, "result");
    let Some(run_event::Payload::Result(response)) = event.payload else {
        panic!("expected result payload");
    };
    let result = response.result.expect("result");
    assert_eq!(result.err_code, 42200);
    assert_eq!(result.fields["message"], "must not be empty");
    assert!(
        stream
            .recv_proto::<RunEvent>()
            .await
            .expect("recv")
            .is_none()
    );

    service.stop().await.expect("stop");
}

#[tokio::test]
async fn stream_run_model_errors_use_terminal_result() {
    let model = ScriptedModel::new(vec![ModelScript::Error(ModelError::new(
        ModelErrorKind::Permanent,
        "model down",
    ))]);
    let (service, client) = start_service(model).await;
    let ctx = Context::default();

    let mut stream = client
        .stream_run_stream(&ctx, &run_request("stream-model-error", "hi"))
        .await
        .expect("open stream");
    let mut terminal = None;
    while let Some(event) = stream.recv_proto::<RunEvent>().await.expect("recv") {
        if let Some(run_event::Payload::Result(response)) = event.payload {
            terminal = Some(response);
        }
    }
    let response = terminal.expect("terminal result");
    let result = response.result.expect("result");
    assert_eq!(result.err_code, 50301);
    assert_eq!(result.message, "model down");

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

    let cancelled = check(
        client
            .cancel_run(
                &ctx,
                &CancelRunRequest {
                    session_id: "cancel-1".to_owned(),
                },
            )
            .await,
    )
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
async fn empty_message_and_unknown_session_use_result_errors() {
    let model = ScriptedModel::new(vec![]);
    let (service, client) = start_service(model).await;
    let ctx = Context::default();

    let bad = check(client.run(&ctx, &run_request("s1", "   ")).await)
        .expect_err("empty message must be rejected");
    assert_eq!(bad.error_code(), ErrorCode::InvalidInput);
    assert_eq!(bad.code(), 42200);
    assert_eq!(
        bad.fields()
            .and_then(|fields| fields.get("message"))
            .map(String::as_str),
        Some("must not be empty")
    );

    let missing = check(
        client
            .get_session(
                &ctx,
                &GetSessionRequest {
                    session_id: "does-not-exist".to_owned(),
                },
            )
            .await,
    )
    .expect_err("unknown session must be rejected");
    assert_eq!(missing.error_code(), ErrorCode::NotFound);
    assert_eq!(missing.code(), 40400);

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
    agent_service::register(service.server(), manager).expect("register");
    service.start().await.expect("start");

    let client = Client::new(registry, Arc::new(RandomSelector), transport);
    let ctx = Context::default();

    let json_agent = AgentServiceClient::new(client.clone(), "agent-api");
    let health = check(json_agent.health(&ctx, &HealthRequest {}).await)
        .expect("health over grpc with JSON");
    assert_eq!(health.status, "ok");

    let proto_agent = AgentServiceClient::new(
        client.with_options(ClientOptions {
            content_type: CONTENT_TYPE_PROTO.to_owned(),
            ..ClientOptions::default()
        }),
        "agent-api",
    );
    let run = check(proto_agent.run(&ctx, &run_request("grpc-1", "hi")).await)
        .expect("run over grpc with protobuf");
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
            "AgentService.Health",
            Bytes::from_static(b"{}"),
            CONTENT_TYPE_JSON,
        )
        .await
        .expect("health");
    let health: serde_json::Value = serde_json::from_slice(&health_body).expect("health json");
    assert_eq!(health["status"], "ok");
    assert_eq!(health["service"], "agent-api");
    assert_eq!(health["maxTurns"], 8);
    assert!(health.get("result").is_none());

    let run_body = client
        .call_raw(
            &ctx,
            "agent-api",
            "AgentService.Run",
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
            "AgentService.GetSession",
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
async fn json_expected_errors_use_common_result() {
    let model = ScriptedModel::new(vec![]);
    let (service, _client) = start_service(model).await;
    let client = service.client().clone();
    let ctx = Context::new("json-result");

    let body = client
        .call_raw(
            &ctx,
            "agent-api",
            "AgentService.Run",
            Bytes::from_static(br#"{"sessionId":"s","message":"   "}"#),
            CONTENT_TYPE_JSON,
        )
        .await
        .expect("result response");
    let value: serde_json::Value = serde_json::from_slice(&body).expect("json");
    assert_eq!(value["result"]["errCode"], 42200);
    assert_eq!(value["result"]["message"], "invalid input: message");
    assert_eq!(value["result"]["fields"]["message"], "must not be empty");

    service.stop().await.expect("stop");
}

#[test]
fn domain_errors_round_trip_through_common_result() {
    for (error, code, message) in [
        (
            AppError::internal(std::io::Error::other("boom")),
            ErrorCode::Internal,
            "internal server error",
        ),
        (
            AppError::new(ErrorCode::Unavailable, "model down"),
            ErrorCode::Unavailable,
            "model down",
        ),
    ] {
        let result = error.to_rpc_result();
        assert_eq!(result.err_code, code.code());
        assert_eq!(result.message, message);
        let restored = AppError::from_rpc_result(&result);
        assert_eq!(restored.error_code(), code);
    }
}

#[tokio::test]
async fn unary_run_model_errors_use_common_result() {
    let model = ScriptedModel::new(vec![ModelScript::Error(ModelError::new(
        ModelErrorKind::Permanent,
        "model down",
    ))]);
    let (service, client) = start_service(model).await;
    let ctx = Context::default();

    let error = check(
        client
            .run(&ctx, &run_request("unary-model-error", "hi"))
            .await,
    )
    .expect_err("model failure");
    assert_eq!(error.error_code(), ErrorCode::Unavailable);
    assert_eq!(error.code(), 50301);
    assert_eq!(error.message(), "model down");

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
            "AgentService.Run",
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
            "AgentService.StreamRun",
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
