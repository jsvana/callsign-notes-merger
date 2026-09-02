use crate::config::GithubConfig;
use anyhow::{Context, Result};
use base64::Engine;
use reqwest::header::{ACCEPT, AUTHORIZATION, USER_AGENT};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tracing::{debug, info};

#[derive(Debug, Deserialize)]
struct ContentsResponse {
    sha: String,
    content: String,
}

#[derive(Debug, Serialize)]
struct CommitAuthor {
    name: String,
    email: String,
}

#[derive(Debug, Serialize)]
struct PutContentsRequest {
    message: String,
    content: String,
    branch: String,
    committer: CommitAuthor,
    #[serde(skip_serializing_if = "Option::is_none")]
    sha: Option<String>,
}

/// Returns true if the two notes files differ in anything other than the
/// `# Generated:` timestamp header. Committing on timestamp-only changes
/// would produce a no-op commit every sync interval.
pub fn content_changed(old: &str, new: &str) -> bool {
    let strip = |s: &str| {
        s.lines()
            .filter(|line| !line.starts_with("# Generated:"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    strip(old) != strip(new)
}

pub struct GithubClient {
    client: reqwest::Client,
    config: GithubConfig,
}

impl GithubClient {
    pub fn new(config: GithubConfig) -> Result<Self> {
        if config.token.is_empty() {
            anyhow::bail!("GitHub token is empty");
        }

        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .context("Failed to build HTTP client")?;

        Ok(Self { client, config })
    }

    fn contents_url(&self) -> String {
        format!(
            "https://api.github.com/repos/{}/{}/contents/{}",
            self.config.owner, self.config.repo, self.config.path
        )
    }

    /// Fetch the current file from the target branch. Returns None if the
    /// file does not exist yet.
    async fn current_file(&self) -> Result<Option<(String, String)>> {
        let url = format!("{}?ref={}", self.contents_url(), self.config.branch);
        debug!("GET {}", url);

        let response = self
            .client
            .get(&url)
            .header(AUTHORIZATION, format!("Bearer {}", self.config.token))
            .header(ACCEPT, "application/vnd.github+json")
            .header(USER_AGENT, "callsign-notes-merger")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .send()
            .await
            .context("Failed to fetch current file from GitHub")?;

        if response.status() == reqwest::StatusCode::NOT_FOUND {
            return Ok(None);
        }

        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            anyhow::bail!("GitHub API error {}: {}", status, body);
        }

        let contents: ContentsResponse = response
            .json()
            .await
            .context("Failed to parse contents response")?;

        // The contents API returns base64 with embedded newlines
        let cleaned: String = contents
            .content
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(cleaned)
            .context("Failed to decode file content")?;
        let text = String::from_utf8(decoded).context("File content is not UTF-8")?;

        Ok(Some((contents.sha, text)))
    }

    /// Commit the merged output to the configured repo, skipping the commit
    /// if nothing but the generation timestamp changed.
    pub async fn push(&self, content: &str, callsign_count: usize) -> Result<()> {
        let existing = self.current_file().await?;

        if let Some((_, ref old_content)) = existing {
            if !content_changed(old_content, content) {
                info!(
                    "No changes to {} beyond timestamp, skipping commit",
                    self.config.path
                );
                return Ok(());
            }
        }

        let request = PutContentsRequest {
            message: format!(
                "Update merged callsign notes ({} callsigns)",
                callsign_count
            ),
            content: base64::engine::general_purpose::STANDARD.encode(content),
            branch: self.config.branch.clone(),
            committer: CommitAuthor {
                name: self.config.commit_author_name.clone(),
                email: self.config.commit_author_email.clone(),
            },
            sha: existing.map(|(sha, _)| sha),
        };

        let response = self
            .client
            .put(self.contents_url())
            .header(AUTHORIZATION, format!("Bearer {}", self.config.token))
            .header(ACCEPT, "application/vnd.github+json")
            .header(USER_AGENT, "callsign-notes-merger")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .json(&request)
            .send()
            .await
            .context("Failed to push file to GitHub")?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            anyhow::bail!("GitHub API error {}: {}", status, body);
        }

        info!(
            "Committed {} to {}/{} branch {}",
            self.config.path, self.config.owner, self.config.repo, self.config.branch
        );

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_timestamp_only_change_is_not_a_change() {
        let old = "# Header\n# Generated: 2026-09-01 12:00:00 UTC\nW6JY 🤓 Jay\n";
        let new = "# Header\n# Generated: 2026-09-02 13:00:00 UTC\nW6JY 🤓 Jay\n";
        assert!(!content_changed(old, new));
    }

    #[test]
    fn test_entry_change_is_a_change() {
        let old = "# Generated: 2026-09-01 12:00:00 UTC\nW6JY 🤓 Jay\n";
        let new = "# Generated: 2026-09-01 12:00:00 UTC\nW6JY 🤓 Jay V\n";
        assert!(content_changed(old, new));
    }

    #[test]
    fn test_new_entry_is_a_change() {
        let old = "# Generated: 2026-09-01 12:00:00 UTC\nW6JY 🤓 Jay\n";
        let new = "# Generated: 2026-09-01 12:00:00 UTC\nK5OHY 🌊 Tim\nW6JY 🤓 Jay\n";
        assert!(content_changed(old, new));
    }
}
