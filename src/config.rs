use serde::Deserialize;
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    pub output_path: PathBuf,

    #[serde(default = "default_sync_interval")]
    pub sync_interval_secs: u64,

    #[serde(default)]
    pub run_once: bool,

    /// Source labels in priority order (highest priority first)
    pub priority_order: Vec<String>,

    /// Map of label -> URL
    pub sources: HashMap<String, String>,

    /// Optional GitHub target: commit the merged output to a repo after
    /// each sync (in addition to writing output_path locally)
    pub github: Option<GithubConfig>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct GithubConfig {
    pub token: String,
    pub owner: String,
    pub repo: String,
    /// Path of the file within the repo
    pub path: String,

    #[serde(default = "default_branch")]
    pub branch: String,

    #[serde(default = "default_commit_author_name")]
    pub commit_author_name: String,

    #[serde(default = "default_commit_author_email")]
    pub commit_author_email: String,
}

fn default_sync_interval() -> u64 {
    3600
}

fn default_branch() -> String {
    "main".to_string()
}

fn default_commit_author_name() -> String {
    "Callsign Notes Merger".to_string()
}

fn default_commit_author_email() -> String {
    "callsign-notes-merger@noreply.github.com".to_string()
}

impl Config {
    pub fn load(path: &PathBuf) -> anyhow::Result<Self> {
        let contents = std::fs::read_to_string(path)?;
        let config: Config = toml::from_str(&contents)?;
        config.validate()?;
        Ok(config)
    }

    fn validate(&self) -> anyhow::Result<()> {
        // Ensure all priority_order labels exist in sources
        for label in &self.priority_order {
            if !self.sources.contains_key(label) {
                anyhow::bail!("Priority label '{}' not found in sources", label);
            }
        }

        // Warn about sources not in priority_order (they'll be appended)
        for label in self.sources.keys() {
            if !self.priority_order.contains(label) {
                tracing::warn!(
                    "Source '{}' not in priority_order, will be appended at end",
                    label
                );
            }
        }

        Ok(())
    }

    /// Get sources in priority order, with unlisted sources appended
    pub fn ordered_sources(&self) -> Vec<(&str, &str)> {
        let mut result: Vec<(&str, &str)> = Vec::new();

        // First, add sources in priority order
        for label in &self.priority_order {
            if let Some(url) = self.sources.get(label) {
                result.push((label.as_str(), url.as_str()));
            }
        }

        // Then, add any sources not in priority_order
        for (label, url) in &self.sources {
            if !self.priority_order.contains(label) {
                result.push((label.as_str(), url.as_str()));
            }
        }

        result
    }
}
