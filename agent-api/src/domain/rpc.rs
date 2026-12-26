//! Typed RPC errors carried in proto responses.
//!
//! Domain errors travel in `common.v1.Result`; transport, codec, and framework
//! failures stay in the rust-micro error envelope.

use crate::generated::{agent::v1 as agent, common::v1::Result as RpcResult};

use super::errors::AppError;

/// Every RPC response that can carry an expected error.
pub trait HasResult {
    /// Reads the optional error envelope.
    fn rpc_result(&self) -> Option<&RpcResult>;
}

macro_rules! impl_has_result {
    ($($response:path),+ $(,)?) => {
        $(
            impl HasResult for $response {
                fn rpc_result(&self) -> Option<&RpcResult> {
                    self.result.as_ref()
                }
            }
        )+
    };
}

impl_has_result!(
    agent::HealthResponse,
    agent::CreateSessionResponse,
    agent::GetSessionResponse,
    agent::RunResponse,
    agent::CancelRunResponse,
    agent::CompactSessionResponse,
);

/// Decodes a client response, turning both wire envelopes into [`AppError`].
///
/// # Errors
/// Fails on a rust-micro error envelope or a `common.v1.Result` error.
pub fn check<T: HasResult>(response: rust_micro::Result<T>) -> Result<T, AppError> {
    let response = response.map_err(AppError::from_micro_error)?;
    if let Some(result) = response.rpc_result() {
        return Err(AppError::from_rpc_result(result));
    }
    Ok(response)
}
