//! Compare the whole output within one listing, but send only its end to the hub.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use super::super::ListingBuildFailure;
use super::{CheckRun, Checks, ListError, Listing, OpenTree};

impl Checks {
    /// The listing, or `None` after recording in `run` why there is none.
    pub(in crate::checks) fn listed_or_noted(
        tree: &OpenTree,
        name: &str,
        listed: std::result::Result<Listing, ListError>,
        run: &mut CheckRun,
    ) -> Option<Listing> {
        match listed {
            Ok(listing) => Some(listing),
            Err(ListError::Deadline) => None,
            Err(ListError::Whole) => {
                run.leave_whole(name);
                None
            }
            // A listing that was ended says nothing about the family.
            Err(ListError::Build(product, _))
                if crate::steps::leave::left()
                    && !run.build_failures.iter().any(|(p, _)| *p == product) =>
            {
                None
            }
            Err(ListError::Output(_)) if crate::steps::leave::left() => None,
            Err(ListError::Build(product, output)) => {
                run.listing_build_failures.push(ListingBuildFailure {
                    family: name.to_owned(),
                    product,
                    output,
                });
                None
            }
            Err(ListError::Output(output)) => {
                super::super::gate::drain::listing_failed(tree, name, &output);
                run.incomplete_families.push((name.to_owned(), output));
                tree.halt();
                None
            }
        }
    }
}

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
        let attempt = (targeted, comparison_key(bytes));
        if self.0.contains(&attempt) {
            return true;
        }
        self.0.push(attempt);
        false
    }
}

/// Rust prints a new numeric thread ID on every run. Compare the rest of each panic
/// header and all other bytes, leaving the log intact for the repair ticket.
fn comparison_key(bytes: Vec<u8>) -> Vec<u8> {
    let Ok(text) = std::str::from_utf8(&bytes) else {
        return bytes;
    };
    let mut key = Vec::with_capacity(bytes.len());
    for line in text.split_inclusive('\n') {
        if line.starts_with("thread '")
            && let Some((name, rest)) = line.split_once("' (")
            && let Some((id, location)) = rest.split_once(") panicked at ")
            && !id.is_empty()
            && id.bytes().all(|b| b.is_ascii_digit())
        {
            key.extend_from_slice(name.as_bytes());
            key.extend_from_slice(b"' (0) panicked at ");
            key.extend_from_slice(location.as_bytes());
        } else {
            key.extend_from_slice(line.as_bytes());
        }
    }
    key
}

pub(in crate::checks) fn tail(path: &Path) -> Option<String> {
    const MAX_BYTES: u64 = 4096;
    let mut log = File::open(path).ok()?;
    let start = log.metadata().ok()?.len().saturating_sub(MAX_BYTES);
    log.seek(SeekFrom::Start(start)).ok()?;
    let mut bytes = Vec::new();
    log.take(MAX_BYTES).read_to_end(&mut bytes).ok()?;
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

#[test]
fn only_the_thread_ids_can_change_in_a_repeated_panic() {
    let mut attempts = Attempts::default();
    let log = |name: &str, id, line, count| {
        format!("thread '{name}' ({id}) panicked at src/lib.rs:{line}:5:\nexpected {count}\nthread 'main' ({id}) panicked at src/main.rs:3:5:\n").into_bytes()
    };
    assert!(!attempts.observe(false, log("worker", 12, 103, 500)));
    assert!(!attempts.observe(false, log("other", 34, 103, 500)));
    assert!(!attempts.observe(false, log("worker", 34, 104, 500)));
    assert!(!attempts.observe(false, log("worker", 34, 103, 501)));
    assert!(!attempts.observe(true, log("worker", 34, 103, 500)));
    assert!(attempts.observe(false, log("worker", 345, 103, 500)));
}
