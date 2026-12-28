//! Formatting checks remembered one by one. A retry usually changes the tree ID, so the whole
//! run is not reused, while the files a formatter reads are often the same: one ticket ran six
//! Rust formatting steps for 133 s across retries. Each command of `[express] formatting` that
//! passes is remembered for an hour by a digest of its declared inputs, its own settings, the
//! tree's path and the version its tool prints. A failed check is never remembered.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Command, Stdio};

use ignite_core::config::Express;
use ignite_core::formatting::FormatCheck;
use ignite_core::inputs::path_matches;
use ignite_git::committed::{self, Snapshot};

use super::PassMemory;
use super::memory::fnv;

/// What an express run may take from earlier passes instead of running.
#[derive(Default)]
pub(super) struct Reuse<'a> {
    /// The build commands, which passed on the same build inputs.
    pub(super) builds: bool,
    /// The formatting checks that are remembered one by one.
    pub(super) formatting: Option<&'a Formatting<'a>>,
}

/// The formatting checks of one express run.
pub(super) struct Formatting<'a> {
    memory: &'a PassMemory,
    section: &'a str,
    /// The digest of each command's inputs, for the commands whose inputs could be read.
    keys: BTreeMap<String, String>,
}

impl<'a> Formatting<'a> {
    /// The checks of `express` on what `snapshot` holds of `tree`, whose section digest is
    /// `section`.
    pub(super) fn new(
        memory: &'a PassMemory,
        section: &'a str,
        tree: &Path,
        express: &Express,
        snapshot: &Snapshot,
    ) -> Self {
        let mut keys = BTreeMap::new();
        if !express.formatting.is_empty()
            && let Ok(entries) = committed::entries(tree, &snapshot.commit)
        {
            let dir = tree.join(&express.dir);
            for check in &express.formatting {
                if let Some(key) = key(tree, &dir, check, &entries) {
                    keys.insert(check.command.clone(), key);
                }
            }
        }
        Self {
            memory,
            section,
            keys,
        }
    }

    /// Whether `command` already passed on the inputs it has now.
    pub(super) fn passed_before(&self, command: &str) -> bool {
        self.keys
            .get(command)
            .is_some_and(|key| self.memory.passed_ago(key, self.section).is_some())
    }

    /// Remembers that `command` passed, when it is a formatting check.
    pub(super) fn passed(&self, command: &str) {
        if let Some(key) = self.keys.get(command) {
            self.memory.remember(key, self.section, None);
        }
    }
}

/// The digest of everything that decides the result of `check`, or `None` when its version
/// command fails.
fn key(tree: &Path, dir: &Path, check: &FormatCheck, files: &[(String, String)]) -> Option<String> {
    let mut words = check.version.split_whitespace();
    let version = Command::new(words.next()?)
        .args(words)
        .current_dir(dir)
        .stdin(Stdio::null())
        .output()
        .ok()
        .filter(|out| out.status.success())?;
    let inputs: Vec<_> = files
        .iter()
        .filter(|(path, _)| check.inputs.iter().any(|p| path_matches(p, path)))
        .collect();
    let text = serde_json::to_string(&(
        check,
        tree.to_string_lossy(),
        String::from_utf8_lossy(&version.stdout),
        inputs,
    ))
    .ok()?;
    // The prefix keeps these keys apart from the tree IDs that whole runs are kept under.
    Some(format!("format:{}", fnv(&text)))
}
