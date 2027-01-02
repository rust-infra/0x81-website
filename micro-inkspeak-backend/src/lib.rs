//! InkSpeak backend built on `rust-micro`.

pub mod app;
pub mod config;
pub mod convert;
pub mod dao;
pub mod domain;
pub mod handler;

pub mod generated {
    #![allow(clippy::all, missing_docs, dead_code, unused_imports, rustdoc::all)]
    include!(concat!(env!("OUT_DIR"), "/rust_micro.rs"));
}

pub use app::App;
pub use config::{Config, ConfigError};
pub use dao::podcast::{MemoryPodcastStore, PodcastStore, PostgresPodcastStore};
