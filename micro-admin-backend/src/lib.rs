//! Moyan and Rehearse admin backend built on `rust-micro`.

#![allow(clippy::result_large_err, clippy::too_many_arguments)]

pub mod app;
pub mod config;
pub mod convert;
pub mod domain;
pub mod handler;
pub mod http;
pub mod repository;
pub mod server;
pub mod services;

pub mod generated {
    #![allow(clippy::all, missing_docs, dead_code, unused_imports, rustdoc::all)]
    include!(concat!(env!("OUT_DIR"), "/rust_micro.rs"));
}

pub use app::App;
pub use config::Config;
pub use repository::{AdminStore, MemoryStore, PostgresStore};
pub use services::Services;
