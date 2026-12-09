use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

pub const DEFAULT_PROVIDER: &str = "google-ai-studio";
pub const DEFAULT_MODEL: &str = "gemini-3.5-flash-lite";
pub const ADVANCED_CURATOR_MODEL: &str = "gemini-4-hydrogen";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentModelOverride {
    pub provider: Option<String>,
    pub model: Option<String>,
}

/// Persistent AI configuration ready for a future standalone Settings window (Step 5).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiSettings {
    pub provider: String,
    pub model: String,
    pub api_key: Option<String>,
    pub agent_overrides: HashMap<String, AgentModelOverride>,
    #[serde(default = "default_log_enabled")]
    pub log_enabled: bool,
    pub log_dir: Option<PathBuf>,
    #[serde(default = "default_log_max_runs")]
    pub log_max_runs: usize,
}

fn default_log_enabled() -> bool {
    true
}

fn default_log_max_runs() -> usize {
    50
}

impl Default for AiSettings {
    fn default() -> Self {
        Self {
            provider: DEFAULT_PROVIDER.to_string(),
            model: DEFAULT_MODEL.to_string(),
            api_key: None,
            agent_overrides: HashMap::new(),
            log_enabled: default_log_enabled(),
            log_dir: None,
            log_max_runs: default_log_max_runs(),
        }
    }
}

impl AiSettings {
    pub fn load(config_dir: Option<&PathBuf>) -> Self {
        let mut settings = Self::default();

        if let Some(dir) = config_dir {
            let file_path = dir.join("ai_settings.json");
            if let Ok(raw) = fs::read_to_string(file_path) {
                if let Ok(parsed) = serde_json::from_str::<AiSettings>(&raw) {
                    settings = parsed;
                }
            }
        }

        let dotenv = read_workspace_dotenv();

        if let Some(provider) = read_var("TRAFFIC_AI_PROVIDER", &dotenv) {
            settings.provider = provider;
        }
        if let Some(model) = read_var("TRAFFIC_AI_MODEL", &dotenv) {
            settings.model = model;
        }
        if let Some(key) = read_var("GEMINI_API_KEY", &dotenv)
            .or_else(|| read_var("GOOGLE_AI_STUDIO_API_KEY", &dotenv))
            .or_else(|| read_var("TRAFFIC_AI_API_KEY", &dotenv))
        {
            settings.api_key = Some(key);
        }
        if let Some(enabled) = read_var("TRAFFIC_AI_LOG_ENABLED", &dotenv) {
            settings.log_enabled = !matches!(
                enabled.to_ascii_lowercase().as_str(),
                "false" | "0" | "no" | "off"
            );
        }
        if let Some(dir) = read_var("TRAFFIC_AI_LOG_DIR", &dotenv) {
            settings.log_dir = Some(PathBuf::from(dir));
        }
        if let Some(max_runs) = read_var("TRAFFIC_AI_LOG_MAX_RUNS", &dotenv) {
            if let Ok(parsed) = max_runs.parse::<usize>() {
                settings.log_max_runs = parsed;
            }
        }

        settings
    }

    pub fn resolve_for_agent(&self, agent_name: &str) -> (String, String) {
        let dotenv = read_workspace_dotenv();
        let env_prefix = format!("AGENT_{}_", agent_name.to_ascii_uppercase());

        let env_provider = read_var(&format!("{env_prefix}PROVIDER"), &dotenv);
        let env_model = read_var(&format!("{env_prefix}MODEL"), &dotenv);

        let override_cfg = self.agent_overrides.get(agent_name);

        let provider = env_provider
            .or_else(|| override_cfg.and_then(|o| o.provider.clone()))
            .unwrap_or_else(|| self.provider.clone());

        let model = env_model
            .or_else(|| override_cfg.and_then(|o| o.model.clone()))
            .unwrap_or_else(|| self.model.clone());

        (provider, model)
    }
}

fn read_var(name: &str, dotenv: &HashMap<String, String>) -> Option<String> {
    if let Ok(val) = std::env::var(name) {
        let trimmed = val.trim().to_string();
        if !trimmed.is_empty() {
            return Some(trimmed);
        }
    }
    dotenv.get(name).cloned()
}

fn read_workspace_dotenv() -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut candidates = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join(".env"));
        if let Some(parent) = cwd.parent() {
            candidates.push(parent.join(".env"));
        }
    }
    for path in candidates {
        let Ok(content) = fs::read_to_string(path) else {
            continue;
        };
        for raw_line in content.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_first_equals() {
                let key = k.trim();
                let val = v.trim().trim_matches('"').trim_matches('\'');
                if !key.is_empty() && !val.is_empty() {
                    map.entry(key.to_string()).or_insert_with(|| val.to_string());
                }
            }
        }
    }
    map
}

trait SplitFirstEquals {
    fn split_first_equals(&self) -> Option<(&str, &str)>;
}

impl SplitFirstEquals for str {
    fn split_first_equals(&self) -> Option<(&str, &str)> {
        self.find('=').map(|idx| (&self[..idx], &self[idx + 1..]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_agent_overrides_work_cleanly() {
        let mut settings = AiSettings::default();
        assert_eq!(settings.provider, DEFAULT_PROVIDER);
        assert_eq!(settings.model, DEFAULT_MODEL);

        settings.agent_overrides.insert(
            "evidence_curator".to_string(),
            AgentModelOverride {
                provider: None,
                model: Some(ADVANCED_CURATOR_MODEL.to_string()),
            },
        );

        let (p1, m1) = settings.resolve_for_agent("video_event_locator");
        assert_eq!(p1, DEFAULT_PROVIDER);
        assert_eq!(m1, DEFAULT_MODEL);

        let (p2, m2) = settings.resolve_for_agent("evidence_curator");
        assert_eq!(p2, DEFAULT_PROVIDER);
        assert_eq!(m2, ADVANCED_CURATOR_MODEL);
    }
}
