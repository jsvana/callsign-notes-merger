# Callsign Notes Merger

A daemon that merges multiple Ham2K PoLo callsign notes files into a single file.

## Features

- Fetch callsign notes from multiple URLs
- Combine notes from all sources (joined with ` | `)
- Configurable source priority order
- Runs as a daemon with configurable sync interval
- Atomic file writes (no partial output)
- Systemd integration

## Installation

```bash
cargo build --release
sudo cp target/release/callsign-notes-merger /opt/callsign-notes-merger/
```

## Usage

```bash
# Run once, output to stdout (for testing)
callsign-notes-merger --config config.toml --once --stdout

# Run once, write to file
callsign-notes-merger --config config.toml --once

# Run as daemon
callsign-notes-merger --config config.toml
```

## Configuration

```toml
output_path = "/var/www/callsign-notes/merged.txt"
sync_interval_secs = 3600
run_once = false

priority_order = ["personal", "qrq-crew", "cwops"]

[sources]
personal = "https://example.com/my-notes.txt"
qrq-crew = "https://example.com/qrq-crew.txt"
cwops = "https://example.com/cwops.txt"
```

See `config/config.example.toml` for more details.

## License

MIT
