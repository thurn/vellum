//! Compare the whole output within one listing, but send only its end to the hub.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

#[derive(Default)]
pub(super) struct Attempts(Vec<(bool, Vec<u8>)>);

impl Attempts {
    /// A targeted attempt and its fallback to the whole family are different commands.
    pub(super) fn repeated(&mut self, targeted: bool, path: &Path) -> bool {
        let Ok(bytes) = std::fs::read(path) else {
            return false;
        };
        self.observe(targeted, bytes)
    }

    fn observe(&mut self, targeted: bool, bytes: Vec<u8>) -> bool {
        let attempt = (targeted, bytes);
        if self.0.contains(&attempt) {
            return true;
        }
        self.0.push(attempt);
        false
    }
}

pub(in crate::checks) fn tail(path: &Path) -> Option<String> {
    let mut log = File::open(path).ok()?;
    let start = log.metadata().ok()?.len().saturating_sub(4096);
    log.seek(SeekFrom::Start(start)).ok()?;
    let mut bytes = Vec::new();
    log.read_to_end(&mut bytes).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    let lines: Vec<_> = text.lines().collect();
    Some(lines[lines.len().saturating_sub(40)..].join("\n"))
}

#[test]
fn different_outputs_and_a_fallback_with_the_same_tail_still_retry() {
    let mut attempts = Attempts::default();
    let log = |first| format!("{first}{}", "x".repeat(5000)).into_bytes();
    assert!(!attempts.observe(true, log(1)));
    assert!(!attempts.observe(false, log(1)));
    assert!(!attempts.observe(false, log(2)));
    assert!(attempts.observe(false, log(1)));
}
