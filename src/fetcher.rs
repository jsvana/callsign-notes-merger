use anyhow::Result;
use std::time::Duration;

pub struct Fetcher {
    client: reqwest::Client,
}

impl Fetcher {
    pub fn new() -> Result<Self> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .user_agent("callsign-notes-merger/0.1")
            .build()?;

        Ok(Self { client })
    }

    pub async fn fetch(&self, url: &str) -> Result<String> {
        tracing::debug!("Fetching {}", url);

        let response = self.client.get(url).send().await?.error_for_status()?;

        let content = response.text().await?;

        tracing::debug!("Fetched {} bytes from {}", content.len(), url);

        Ok(content)
    }
}

impl Default for Fetcher {
    fn default() -> Self {
        Self::new().expect("Failed to create HTTP client")
    }
}
