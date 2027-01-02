//! Rehearse speaking coach backend built on `rust-micro`.

pub mod app;
pub mod config;
pub mod convert;
pub mod domain;
pub mod handler;
pub mod http;
pub mod llm;
pub mod repository;
pub mod scenarios;
pub mod server;

pub mod generated {
    #![allow(clippy::all, missing_docs, dead_code, unused_imports, rustdoc::all)]
    include!(concat!(env!("OUT_DIR"), "/rust_micro.rs"));
}

pub use app::App;
pub use config::{Config, ConfigError};
pub use repository::{MemoryStore, PostgresStore, Store};
