use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use uuid::Uuid;
use yxplog_openapi::models::{Contest, ContestTemplate, CreateContestRequest, Qso};

#[derive(Debug, Default, Serialize, Deserialize)]
struct DbFile {
    logs: Vec<Qso>,
}

#[derive(Debug, Serialize, Deserialize)]
struct StoredContest {
    name: String,
    contest_type: String,
    year: i32,
    start: i64,
    end: i64,
}

pub struct Store {
    db_path: PathBuf,
    contests_dir: PathBuf,
    templates_path: PathBuf,
    logs: RwLock<Vec<Qso>>,
}

impl Store {
    pub fn load(db_path: PathBuf, contests_dir: PathBuf, templates_path: PathBuf) -> io::Result<Self> {
        let logs = if db_path.exists() {
            let content = std::fs::read_to_string(&db_path)?;
            serde_json::from_str::<DbFile>(&content)
                .map(|db| db.logs)
                .unwrap_or_default()
        } else {
            Vec::new()
        };

        Ok(Self {
            db_path,
            contests_dir,
            templates_path,
            logs: RwLock::new(logs),
        })
    }

    async fn persist_logs(&self, logs: &[Qso]) -> io::Result<()> {
        if let Some(parent) = self.db_path.parent().filter(|p| !p.as_os_str().is_empty()) {
            tokio::fs::create_dir_all(parent).await?;
        }
        let payload = serde_json::to_vec_pretty(&serde_json::json!({ "logs": logs }))
            .map_err(io::Error::other)?;
        // Atomic replace avoids half-written db.json if interrupted.
        let tmp_path = self.db_path.with_extension("json.tmp");
        tokio::fs::write(&tmp_path, payload).await?;
        tokio::fs::rename(&tmp_path, &self.db_path).await
    }

    pub async fn register(&self, qso: Qso) -> io::Result<()> {
        let mut logs = self.logs.write().await;
        logs.push(qso);
        self.persist_logs(&logs).await
    }

    pub async fn register_many(&self, new_qsos: Vec<Qso>) -> io::Result<()> {
        if new_qsos.is_empty() {
            return Ok(());
        }
        let mut logs = self.logs.write().await;
        logs.extend(new_qsos);
        self.persist_logs(&logs).await
    }

    pub async fn edit(&self, id: i64, updated: Qso) -> io::Result<bool> {
        let mut logs = self.logs.write().await;
        let Some(entry) = logs.iter_mut().find(|log| log.id == id) else {
            return Ok(false);
        };
        *entry = updated;
        self.persist_logs(&logs).await?;
        Ok(true)
    }

    pub async fn get_since(&self, since_id: Option<i64>) -> Vec<Qso> {
        let logs = self.logs.read().await;
        match since_id {
            Some(id) => {
                let start = logs
                    .iter()
                    .position(|log| log.id == id)
                    .map(|idx| idx + 1)
                    .unwrap_or(0);
                logs[start..].to_vec()
            }
            None => {
                let start = logs.len().saturating_sub(20);
                logs[start..].to_vec()
            }
        }
    }

    pub async fn all_logs(&self) -> Vec<Qso> {
        self.logs.read().await.clone()
    }

    pub async fn search_by_call(&self, call_query: &str) -> Vec<Qso> {
        let needle = call_query.to_uppercase();
        let logs = self.logs.read().await;
        logs.iter()
            .filter(|log| log.call.to_uppercase().contains(&needle))
            .cloned()
            .collect()
    }

    pub async fn list_contests(&self) -> io::Result<Vec<Contest>> {
        if !self.contests_dir.exists() {
            return Ok(Vec::new());
        }
        let mut entries = tokio::fs::read_dir(&self.contests_dir).await?;
        let mut contests = Vec::new();
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            let Some(id) = path.file_stem().and_then(|s| s.to_str()).map(str::to_owned) else {
                continue;
            };
            let content = tokio::fs::read_to_string(&path).await?;
            if let Ok(stored) = serde_json::from_str::<StoredContest>(&content) {
                contests.push(Contest {
                    id,
                    name: stored.name,
                    contest_type: stored.contest_type,
                    year: stored.year,
                    start: stored.start,
                    end: stored.end,
                });
            }
        }
        Ok(contests)
    }

    pub async fn create_contest(&self, req: &CreateContestRequest) -> io::Result<Contest> {
        tokio::fs::create_dir_all(&self.contests_dir).await?;
        let id = Uuid::new_v4().to_string();
        let stored = StoredContest {
            name: req.name.clone(),
            contest_type: req.contest_type.clone(),
            year: req.year,
            start: req.start,
            end: req.end,
        };
        let path = self.contests_dir.join(format!("{id}.json"));
        let payload = serde_json::to_vec_pretty(&stored).map_err(io::Error::other)?;
        tokio::fs::write(&path, payload).await?;
        Ok(Contest {
            id,
            name: stored.name,
            contest_type: stored.contest_type,
            year: stored.year,
            start: stored.start,
            end: stored.end,
        })
    }

    pub async fn delete_contest(&self, id: &str) -> Result<(), DeleteContestError> {
        if !is_safe_id(id) {
            return Err(DeleteContestError::InvalidId);
        }
        let path = self.contests_dir.join(format!("{id}.json"));
        match tokio::fs::remove_file(&path).await {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Err(DeleteContestError::NotFound),
            Err(e) => Err(DeleteContestError::Io(e)),
        }
    }

    pub async fn list_templates(&self) -> Vec<ContestTemplate> {
        read_templates(&self.templates_path).await
    }
}

pub enum DeleteContestError {
    InvalidId,
    NotFound,
    Io(io::Error),
}

fn is_safe_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

async fn read_templates(path: &Path) -> Vec<ContestTemplate> {
    match tokio::fs::read_to_string(path).await {
        Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}
