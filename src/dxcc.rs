use std::path::Path;

use regex::Regex;
use serde::Deserialize;
use tracing::warn;

#[derive(Debug, Clone)]
pub struct DxccEntity {
    pub name: String,
    pub country_code: String,
    pub flag: String,
    regex: Regex,
}

#[derive(Debug, Deserialize)]
struct DxccFile {
    dxcc: Vec<RawDxccEntity>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawDxccEntity {
    name: String,
    country_code: String,
    flag: String,
    prefix_regex: String,
    deleted: bool,
}

#[derive(Debug, Default)]
pub struct DxccDatabase {
    entities: Vec<DxccEntity>,
}

impl DxccDatabase {
    pub fn load(path: &Path) -> Self {
        let Ok(content) = std::fs::read_to_string(path) else {
            warn!(path = %path.display(), "Failed to read DXCC database; country lookup disabled");
            return Self::default();
        };
        let Ok(parsed) = serde_json::from_str::<DxccFile>(&content) else {
            warn!(path = %path.display(), "Failed to parse DXCC database; country lookup disabled");
            return Self::default();
        };

        let entities = parsed
            .dxcc
            .into_iter()
            .filter(|e| !e.deleted && !e.prefix_regex.is_empty())
            .filter_map(|e| {
                Regex::new(&e.prefix_regex).ok().map(|regex| DxccEntity {
                    name: e.name,
                    country_code: e.country_code,
                    flag: e.flag,
                    regex,
                })
            })
            .collect();

        Self { entities }
    }

    pub fn lookup(&self, callsign: &str) -> Option<&DxccEntity> {
        let upper = callsign.to_uppercase();
        self.entities.iter().find(|e| e.regex.is_match(&upper))
    }
}
