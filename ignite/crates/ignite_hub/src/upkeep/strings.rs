//! Text helpers shared by upkeep's steps.

use ignite_core::time::Timestamp;
use ignite_store::{Result, StoreError};

/// Bytes as lowercase hexadecimal.
pub(super) fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        })
}

/// The last `lines` lines of `text`.
pub(super) fn tail(text: &str, lines: usize) -> String {
    let all: Vec<&str> = text.lines().collect();
    all[all.len().saturating_sub(lines)..].join("\n")
}

/// Parses a time stored in the hub's database.
pub(super) fn parse_time(text: &str) -> Result<Timestamp> {
    Timestamp::parse(text)
        .map_err(|error| StoreError::Invalid(format!("stored time {text:?}: {error}")))
}
