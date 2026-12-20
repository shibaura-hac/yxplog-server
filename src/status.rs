use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use yxplog_openapi::models::ClientSession;

const SESSION_TTL_MS: i64 = 30_000;

pub struct StatusTracker {
    started_at: Instant,
    sessions: Mutex<HashMap<String, ClientSession>>,
}

impl Default for StatusTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl StatusTracker {
    pub fn new() -> Self {
        Self {
            started_at: Instant::now(),
            sessions: Mutex::new(HashMap::new()),
        }
    }

    pub fn uptime_secs(&self) -> i64 {
        self.started_at.elapsed().as_secs() as i64
    }

    pub fn record_activity(&self, id: String, operator: String, agent: String, path: Option<String>) {
        let now_ms = now_epoch_ms();
        let mut guard = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
        guard.insert(
            id.clone(),
            ClientSession {
                id,
                operator,
                agent,
                last_seen: now_ms,
                path,
            },
        );
    }

    pub fn active_sessions(&self) -> Vec<ClientSession> {
        let now_ms = now_epoch_ms();
        let mut guard = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
        // Prune expired sessions so the map stays bounded over long uptimes.
        guard.retain(|_, s| now_ms - s.last_seen < SESSION_TTL_MS);
        guard.values().cloned().collect()
    }
}

pub fn now_epoch_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}
