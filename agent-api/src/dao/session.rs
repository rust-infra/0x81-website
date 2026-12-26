//! In-process session storage.

use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

use crate::domain::SessionEntry;

/// Stores live agent sessions by id; the current backend is process memory.
#[derive(Default)]
pub struct SessionDao {
    sessions: RwLock<HashMap<String, Arc<SessionEntry>>>,
}

impl SessionDao {
    /// Creates an empty session store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Looks up a session by its normalized id.
    #[must_use]
    pub fn get(&self, session_id: &str) -> Option<Arc<SessionEntry>> {
        self.sessions
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(session_id)
            .cloned()
    }

    /// Returns the session for `id`, creating it with `create` when absent.
    pub fn get_or_insert_with(
        &self,
        id: String,
        create: impl FnOnce(&str) -> Arc<SessionEntry>,
    ) -> Arc<SessionEntry> {
        if let Some(entry) = self.get(&id) {
            return entry;
        }
        let mut sessions = self
            .sessions
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(entry) = sessions.get(&id) {
            return Arc::clone(entry);
        }
        let entry = create(&id);
        sessions.insert(id, Arc::clone(&entry));
        entry
    }
}
