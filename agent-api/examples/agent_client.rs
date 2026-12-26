//! Minimal client for the agent API service.
//!
//! ```bash
//! cargo run --example agent_client -- health
//! cargo run --example agent_client -- create demo
//! cargo run --example agent_client -- run demo "hello"
//! cargo run --example agent_client -- stream demo "hello"
//! cargo run --example agent_client -- session demo
//! ```

use std::sync::Arc;

use agent_api::{
    check,
    handler::{
        AgentServiceClient,
        pb::{
            CreateSessionRequest, GetSessionRequest, HealthRequest, RunEvent, RunRequest, run_event,
        },
    },
};
use rust_micro::{
    client::Client, cmd::Config, prelude::*, registry::Registry, selector::RandomSelector,
    transport::Transport,
};

fn env_or(name: &str, default: &str) -> String {
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| default.to_owned())
}

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    rust_micro::logger::init_from_env()?;
    rust_micro::register_plugins();

    let mut config = Config::from_env_and_args()?;
    if std::env::var_os("MICRO_TRANSPORT").is_none() {
        config.transport = "grpc".to_owned();
    }
    let registry: Arc<dyn Registry> = config.build_registry()?;
    let transport: Arc<dyn Transport> = config.build_transport()?;
    let client = Client::new(registry, Arc::new(RandomSelector), transport);
    let service = env_or("AGENT_SERVICE_NAME", "agent-api");
    let agent = AgentServiceClient::new(client, service);
    let ctx = Context::default();

    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.first().map(String::as_str) {
        Some("health") => {
            let health = check(agent.health(&ctx, &HealthRequest {}).await)?;
            println!(
                "status={} service={} version={} provider={} model={} max_turns={}",
                health.status,
                health.service,
                health.version,
                health.provider,
                health.model,
                health.max_turns
            );
        }
        Some("create") => {
            let session_id = arguments.get(1).cloned().unwrap_or_default();
            let created = check(
                agent
                    .create_session(&ctx, &CreateSessionRequest { session_id })
                    .await,
            )?;
            println!("{}", created.session_id);
        }
        Some("run") => {
            let session_id = arguments.get(1).cloned().unwrap_or_default();
            let message = arguments
                .iter()
                .skip(2)
                .cloned()
                .collect::<Vec<_>>()
                .join(" ");
            let response = check(agent.run(&ctx, &run_request(session_id, message)).await)?;
            println!("{}", response.reply);
        }
        Some("stream") => {
            let session_id = arguments.get(1).cloned().unwrap_or_default();
            let message = arguments
                .iter()
                .skip(2)
                .cloned()
                .collect::<Vec<_>>()
                .join(" ");
            let mut stream = agent
                .stream_run_stream(&ctx, &run_request(session_id, message))
                .await?;
            while let Some(event) = stream.recv_proto::<RunEvent>().await? {
                match event.payload {
                    Some(run_event::Payload::EventJson(json)) => {
                        println!("event {}: {}", event.kind, json);
                    }
                    Some(run_event::Payload::Result(response)) => {
                        if let Some(result) = response.result {
                            println!("error {}: {}", result.err_code, result.message);
                        } else {
                            println!("[{}] {}", response.stop, response.reply);
                        }
                    }
                    None => {}
                }
            }
        }
        Some("session") => {
            let session_id = arguments.get(1).cloned().unwrap_or_default();
            let session = check(
                agent
                    .get_session(&ctx, &GetSessionRequest { session_id })
                    .await,
            )?;
            println!(
                "session={} turns={} messages={}\n{}",
                session.session_id, session.total_turns, session.message_count, session.state_json
            );
        }
        _ => {
            eprintln!(
                "usage: agent_client <health|create|run|stream|session> [session_id] [message...]"
            );
        }
    }
    Ok(())
}

fn run_request(session_id: String, message: String) -> RunRequest {
    RunRequest {
        session_id,
        message,
        run_id: String::new(),
        max_total_turns: None,
    }
}
