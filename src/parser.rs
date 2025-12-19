use regex::Regex;
use std::sync::LazyLock;

/// A single callsign note entry
#[derive(Debug, Clone)]
pub struct NoteEntry {
    pub callsign: String,
    pub note: String,
    pub source_label: String,
}

impl NoteEntry {
    /// Format entry for output
    pub fn to_line(&self) -> String {
        format!("{} {}", self.callsign, self.note)
    }
}

// Regex to validate callsigns: 1-2 letters, 1 digit, 1-4 letters
// Also handles prefixes like VK, VE, etc.
static CALLSIGN_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Z]{1,2}\d[A-Z]{1,4}$").unwrap());

/// Parse a callsign notes file content
pub fn parse_notes(content: &str, source_label: &str) -> Vec<NoteEntry> {
    let mut entries = Vec::new();

    for line in content.lines() {
        let line = line.trim();

        // Skip empty lines and comments
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        if let Some(entry) = parse_line(line, source_label) {
            entries.push(entry);
        }
    }

    entries
}

fn parse_line(line: &str, source_label: &str) -> Option<NoteEntry> {
    let mut parts = line.splitn(2, char::is_whitespace);

    let callsign = parts.next()?.trim().to_uppercase();

    // Validate callsign format
    if !CALLSIGN_REGEX.is_match(&callsign) {
        tracing::debug!("Skipping invalid callsign: {}", callsign);
        return None;
    }

    let note = parts.next().unwrap_or("").trim().to_string();

    Some(NoteEntry {
        callsign,
        note,
        source_label: source_label.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_line_with_emoji() {
        let entry = parse_line("W6JSV ⚓ QRQ Crew", "test").unwrap();
        assert_eq!(entry.callsign, "W6JSV");
        assert_eq!(entry.note, "⚓ QRQ Crew");
    }

    #[test]
    fn test_parse_line_without_emoji() {
        let entry = parse_line("K4MW Member since 2020", "test").unwrap();
        assert_eq!(entry.callsign, "K4MW");
        assert_eq!(entry.note, "Member since 2020");
    }

    #[test]
    fn test_invalid_callsign() {
        assert!(parse_line("INVALID test", "test").is_none());
        assert!(parse_line("123ABC test", "test").is_none());
    }
}
