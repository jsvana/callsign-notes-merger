use crate::parser::NoteEntry;
use chrono::Utc;
use std::collections::HashMap;

pub struct Merger;

impl Merger {
    pub fn new() -> Self {
        Self
    }

    /// Merge entries from multiple sources
    /// Notes from all sources are combined (in priority order)
    pub fn merge(&self, all_entries: Vec<Vec<NoteEntry>>) -> Vec<NoteEntry> {
        // Collect all entries by callsign, preserving order
        let mut entries_by_callsign: HashMap<String, Vec<NoteEntry>> = HashMap::new();

        for entries in all_entries {
            for entry in entries {
                entries_by_callsign
                    .entry(entry.callsign.clone())
                    .or_default()
                    .push(entry);
            }
        }

        // Build merged entries
        let mut merged: Vec<NoteEntry> = Vec::new();

        for (callsign, entries) in entries_by_callsign {
            // Combine notes from all sources
            let combined_note = entries
                .iter()
                .map(|e| e.note.as_str())
                .collect::<Vec<_>>()
                .join(" | ");

            let source_label = entries
                .first()
                .map(|e| e.source_label.clone())
                .unwrap_or_default();

            merged.push(NoteEntry {
                callsign,
                note: combined_note,
                source_label,
            });
        }

        // Sort by callsign for consistent output
        merged.sort_by(|a, b| a.callsign.cmp(&b.callsign));

        merged
    }

    /// Format merged entries as output string
    pub fn format_output(&self, entries: &[NoteEntry], source_labels: &[&str]) -> String {
        let mut output = String::new();

        // Header
        output.push_str("# Merged Callsign Notes for Ham2K PoLo\n");
        output.push_str(&format!(
            "# Generated: {}\n",
            Utc::now().format("%Y-%m-%d %H:%M:%S UTC")
        ));
        output.push_str("# Sources (in priority order):\n");

        for (i, label) in source_labels.iter().enumerate() {
            output.push_str(&format!("#   {}. {}\n", i + 1, label));
        }

        output.push_str("#\n");
        output.push_str("# Do not edit manually - this file is auto-generated\n");
        output.push('\n');

        // Entries
        for entry in entries {
            output.push_str(&entry.to_line());
            output.push('\n');
        }

        output
    }
}

impl Default for Merger {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_entry(call: &str, note: &str, source: &str) -> NoteEntry {
        NoteEntry {
            callsign: call.to_string(),
            note: note.to_string(),
            source_label: source.to_string(),
        }
    }

    #[test]
    fn test_notes_combined() {
        let merger = Merger::new();

        let source1 = vec![make_entry("W6JSV", "⚓ QRQ Crew", "qrq")];
        let source2 = vec![
            make_entry("W6JSV", "🎓 CWOps #3850", "cwops"),
            make_entry("K4MW", "🎓 CWOps", "cwops"),
        ];

        let merged = merger.merge(vec![source1, source2]);

        assert_eq!(merged.len(), 2);

        let w6jsv = merged.iter().find(|e| e.callsign == "W6JSV").unwrap();
        assert_eq!(w6jsv.note, "⚓ QRQ Crew | 🎓 CWOps #3850");
    }

    #[test]
    fn test_single_source_entry() {
        let merger = Merger::new();

        let source1 = vec![make_entry("K4MW", "⚓ QRQ Crew", "qrq")];

        let merged = merger.merge(vec![source1]);

        assert_eq!(merged.len(), 1);
        let k4mw = &merged[0];
        assert_eq!(k4mw.note, "⚓ QRQ Crew");
    }
}
