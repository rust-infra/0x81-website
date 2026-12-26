//! Agent's domain: session ownership, run lifecycle, model construction, and
//! the RPC result envelope.

pub mod errors;
pub mod manager;
pub mod model;
pub mod rpc;

pub use errors::{AppError, ErrorCode};
pub use manager::{EventEnvelope, RunHandle, RuntimeInfo, SessionEntry, SessionManager, not_found};
pub use model::{ModelConfigError, build_model};
pub use rpc::{HasResult, check};
