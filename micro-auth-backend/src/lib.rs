//! User authentication and JWT service built on `rust-micro`.
//!
//! The service exposes:
//! - proto-first `auth.v1.AuthService` RPCs (`VerifyToken`, `Health`), consumed
//!   by `micro-gateway`;
//! - a public HTTP listener for `/api/auth/*` login endpoints, `/me`, `/stats`,
//!   and `/health`;
//! - an internal-only HTTP listener for `/internal/auth/verify` and `/health`.

pub mod config;
pub mod domain;
pub mod handler;
pub mod http;
pub mod repository;
pub mod server;
pub mod service;

pub mod generated {
    #![allow(clippy::all, missing_docs, dead_code, unused_imports, rustdoc::all)]
    include!(concat!(env!("OUT_DIR"), "/rust_micro.rs"));
}

pub use config::{Config, ConfigError};
pub use repository::{AuthRepository, MemoryAuthRepository, PostgresAuthRepository};
pub use service::AuthDomain;
