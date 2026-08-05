use std::{fs, path::PathBuf};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WorkbookMapping {
    pub sheet_name: Option<String>,
    pub header_row_hint: Option<u32>,
    pub key_header: String,
    pub value_header: String,
    pub name_header: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum MatchingMode {
    Exact,
    ExactThenFuzzy,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MatchingOptions {
    pub mode: MatchingMode,
    pub fuzzy_threshold: f64,
}

impl Default for MatchingOptions {
    fn default() -> Self {
        Self {
            mode: MatchingMode::Exact,
            fuzzy_threshold: 0.92,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub created_at: String,
    pub updated_at: String,
    pub last_used_at: Option<String>,
    pub source: WorkbookMapping,
    pub destination: WorkbookMapping,
    pub matching: MatchingOptions,
}

impl Profile {
    pub fn normalize_for_save(mut self) -> Self {
        let now = Utc::now().to_rfc3339();
        if self.id.trim().is_empty() {
            self.id = Uuid::new_v4().to_string();
        }
        if self.created_at.trim().is_empty() {
            self.created_at = now.clone();
        }
        self.updated_at = now;
        self.schema_version = 1;
        self.name = self.name.trim().to_owned();
        self.source.key_header = self.source.key_header.trim().to_owned();
        self.source.value_header = self.source.value_header.trim().to_owned();
        self.destination.key_header = self.destination.key_header.trim().to_owned();
        self.destination.value_header = self.destination.value_header.trim().to_owned();
        self.matching.fuzzy_threshold = self.matching.fuzzy_threshold.clamp(0.0, 1.0);
        self
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("Give this profile a name, such as 'DS Lab — Midterm'.".into());
        }
        for (label, value) in [
            ("Source matching header", &self.source.key_header),
            ("Source mark header", &self.source.value_header),
            ("Destination matching header", &self.destination.key_header),
            ("Destination mark header", &self.destination.value_header),
        ] {
            if value.trim().is_empty() {
                return Err(format!("{label} cannot be empty."));
            }
        }
        Ok(())
    }
}

fn profiles_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|error| format!("Could not find the REMAP settings folder: {error}"))?;
    fs::create_dir_all(&dir)
        .map_err(|error| format!("Could not create the REMAP settings folder: {error}"))?;
    Ok(dir.join("profiles.json"))
}

pub fn load(app: &AppHandle) -> Result<Vec<Profile>, String> {
    let path = profiles_path(app)?;
    if !path.exists() {
        return Ok(Vec::new());
    }
    let contents = fs::read_to_string(&path)
        .map_err(|error| format!("Could not read saved profiles: {error}"))?;
    let mut profiles: Vec<Profile> = serde_json::from_str(&contents)
        .map_err(|error| format!("Saved profiles are not valid JSON: {error}"))?;
    profiles.sort_by(|a, b| {
        b.last_used_at
            .as_deref()
            .unwrap_or(&b.updated_at)
            .cmp(a.last_used_at.as_deref().unwrap_or(&a.updated_at))
    });
    Ok(profiles)
}

fn persist(app: &AppHandle, profiles: &[Profile]) -> Result<(), String> {
    let path = profiles_path(app)?;
    let temporary = path.with_extension("json.tmp");
    let contents = serde_json::to_string_pretty(profiles)
        .map_err(|error| format!("Could not serialize profiles: {error}"))?;
    fs::write(&temporary, contents)
        .map_err(|error| format!("Could not write saved profiles: {error}"))?;
    if path.exists() {
        fs::remove_file(&path)
            .map_err(|error| format!("Could not replace saved profiles: {error}"))?;
    }
    fs::rename(&temporary, &path)
        .map_err(|error| format!("Could not finish saving profiles: {error}"))
}

pub fn upsert(app: &AppHandle, profile: Profile) -> Result<Profile, String> {
    let profile = profile.normalize_for_save();
    profile.validate()?;
    let mut profiles = load(app)?;
    if let Some(existing) = profiles.iter_mut().find(|item| item.id == profile.id) {
        *existing = profile.clone();
    } else {
        profiles.push(profile.clone());
    }
    persist(app, &profiles)?;
    Ok(profile)
}

pub fn delete(app: &AppHandle, id: &str) -> Result<(), String> {
    let mut profiles = load(app)?;
    profiles.retain(|profile| profile.id != id);
    persist(app, &profiles)
}
