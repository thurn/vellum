//! Persistent command history for the console line editor.

use std::fs;
use std::io;
use std::path::Path;

/// Maximum number of history lines kept on disk and in memory.
pub const MAX_HISTORY_LINES: usize = 1_000;

/// Filename stored in the application data folder.
pub const HISTORY_FILE_NAME: &str = "console_history.txt";

/// Ordered command history (oldest first, newest last).
///
/// Duplicates are stored once at their newest position, lines starting with a space are not
/// saved, and the list is capped at `max_entries` (default [`MAX_HISTORY_LINES`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct History {
    entries: Vec<String>,
    max_entries: usize,
}

impl Default for History {
    fn default() -> Self {
        Self::new(MAX_HISTORY_LINES)
    }
}

impl History {
    /// Creates an empty history capped at `max_entries`.
    pub fn new(max_entries: usize) -> Self {
        Self {
            entries: Vec::new(),
            max_entries,
        }
    }

    /// Records a command line unless it is empty, whitespace-only, or starts with a space.
    pub fn push(&mut self, line: &str) {
        if line.starts_with(' ') || line.trim().is_empty() || self.max_entries == 0 {
            return;
        }
        self.entries.retain(|existing| existing != line);
        self.entries.push(line.to_owned());
        if self.entries.len() > self.max_entries {
            let excess = self.entries.len() - self.max_entries;
            self.entries.drain(0..excess);
        }
    }

    /// All saved entries from oldest to newest.
    pub fn entries(&self) -> &[String] {
        &self.entries
    }

    /// The most recently saved command, if any.
    pub fn last(&self) -> Option<&str> {
        self.entries.last().map(String::as_str)
    }

    /// Returns the newest history entry that starts with `prefix` and is strictly longer.
    pub fn newest_with_prefix(&self, prefix: &str) -> Option<&str> {
        if prefix.is_empty() {
            return None;
        }
        self.entries
            .iter()
            .rev()
            .find(|entry| entry.starts_with(prefix) && entry.len() > prefix.len())
            .map(String::as_str)
    }

    /// Loads newline-delimited entries from `text`, applying the normal deduplication and cap.
    pub fn load_from_str(&mut self, text: &str) {
        for line in text.lines() {
            self.push(line);
        }
    }

    /// Serializes entries as newline-delimited text for `console_history.txt`.
    pub fn to_file_string(&self) -> String {
        if self.entries.is_empty() {
            return String::new();
        }
        let mut out = self.entries.join("\n");
        out.push('\n');
        out
    }

    /// Loads history from `path` if it exists. Missing files are treated as empty history.
    pub fn load_file(&mut self, path: &Path) -> io::Result<()> {
        match fs::read_to_string(path) {
            Ok(text) => {
                self.load_from_str(&text);
                Ok(())
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(err) => Err(err),
        }
    }

    /// Writes the current history to `path`, creating parent directories if needed.
    pub fn save_file(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, self.to_file_string())
    }
}
