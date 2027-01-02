//! Data access: domain models, repository contracts and implementations.

pub mod admin;
pub mod admin_collect;
pub mod coach;
pub mod config;
pub mod learning;
pub mod podcast;
pub mod podcast_store;
pub mod postgres;
pub mod repository;
pub mod sqlite;
pub mod stt;
pub mod tts;
pub mod typing;
pub mod user;
pub mod vocabulary;

pub use admin::*;
pub use admin_collect::*;
pub use coach::*;
pub use config::*;
pub use learning::*;
pub use podcast::*;
pub use podcast_store::{MemoryPodcastStore, PodcastStore, PostgresPodcastStore};
pub use postgres::PostgresRepositories;
pub use repository::*;
pub use sqlite::SqliteRepositories;
pub use stt::*;
pub use tts::*;
pub use typing::*;
pub use user::*;
pub use vocabulary::*;
