use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;
use std::time::Duration;
use tokio::time::sleep;
use tracing::{error, info, warn};

mod config;
mod fetcher;
mod github;
mod merger;
mod parser;

use config::Config;
use fetcher::Fetcher;
use github::GithubClient;
use merger::Merger;

#[derive(Parser)]
#[command(name = "callsign-notes-merger")]
#[command(about = "Merge multiple Ham2K PoLo callsign notes files")]
struct Cli {
    /// Path to config file
    #[arg(short, long, default_value = "config.toml")]
    config: PathBuf,

    /// Run once and exit (override config)
    #[arg(long)]
    once: bool,

    /// Print output to stdout instead of file (for testing)
    #[arg(long)]
    stdout: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("callsign_notes_merger=info".parse()?),
        )
        .init();

    let cli = Cli::parse();
    let config = Config::load(&cli.config)?;

    let run_once = cli.once || config.run_once;

    info!("Starting callsign notes merger daemon");
    info!("Output path: {:?}", config.output_path);
    info!("Sources: {:?}", config.priority_order);

    loop {
        if let Err(e) = sync_once(&config, cli.stdout).await {
            error!("Sync failed: {}", e);
        }

        if run_once {
            info!("Run-once mode, exiting");
            break;
        }

        info!("Sleeping for {} seconds", config.sync_interval_secs);
        sleep(Duration::from_secs(config.sync_interval_secs)).await;
    }

    Ok(())
}

async fn sync_once(config: &Config, to_stdout: bool) -> Result<()> {
    info!("Starting sync");

    let fetcher = Fetcher::new()?;
    let merger = Merger::new();

    let ordered_sources = config.ordered_sources();
    let mut all_entries = Vec::new();
    let mut source_labels = Vec::new();

    // Fetch all sources
    for (label, url) in &ordered_sources {
        match fetcher.fetch(url).await {
            Ok(content) => {
                let entries = parser::parse_notes(&content, label);
                info!("Fetched {} entries from {} ({})", entries.len(), label, url);
                all_entries.push(entries);
                source_labels.push(*label);
            }
            Err(e) => {
                warn!("Failed to fetch {} ({}): {}", label, url, e);
                // Continue with other sources
            }
        }
    }

    if all_entries.is_empty() {
        anyhow::bail!("No sources could be fetched");
    }

    // Merge entries
    let merged = merger.merge(all_entries);
    info!("Merged {} unique callsigns", merged.len());

    // Format output
    let output = merger.format_output(&merged, &source_labels);

    // Write output
    if to_stdout {
        println!("{}", output);
    } else {
        // Ensure parent directory exists
        if let Some(parent) = config.output_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        // Write atomically (write to temp, then rename)
        let temp_path = config.output_path.with_extension("tmp");
        std::fs::write(&temp_path, &output)?;
        std::fs::rename(&temp_path, &config.output_path)?;

        info!("Wrote {} bytes to {:?}", output.len(), config.output_path);
    }

    if let Some(github_config) = &config.github {
        let client = GithubClient::new(github_config.clone())?;
        client.push(&output, merged.len()).await?;
    }

    Ok(())
}
