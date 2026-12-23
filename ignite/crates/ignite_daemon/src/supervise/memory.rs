//! Keeps one command from exhausting the machine's memory ("Memory limits on Linux" in
//! `docs/ignite.md`).
//!
//! On 2026-12-19 a test program that grew to between 16 and 27 GB on each run filled the memory that all of
//! Ignite's processes shared, and the kernel, choosing among all of them, also ended compilers
//! and supervisors that had done nothing wrong.

use std::fs;
use std::path::Path;
use std::process::Command;

use ignite_os::confine::{Confinement, Victim, all_runs_limit_bytes, run_limit_bytes};
use ignite_os::system::total_memory_bytes;

use super::SpecFile;
use crate::clid::start::TURN_VARIABLE;

/// The memory limit in megabytes, in place of [`run_limit_bytes`], in the command spec's
/// environment. For tests, which cannot fill the machine's memory.
pub const MEMORY_LIMIT_MB: &str = "IGNITE_MEMORY_LIMIT_MB";

/// Written to the run directory of a command that ran out of memory: a sentence that says so.
const OUT_OF_MEMORY: &str = "out-of-memory";

const MIB: u64 = 1024 * 1024;

/// A command's memory limit.
pub(super) struct MemoryLimit {
    confinement: Confinement,
    bytes: u64,
}

impl MemoryLimit {
    /// Makes the limit for the command of the run directory `dir`, or `None` where commands
    /// cannot be limited.
    pub(super) fn open(spec: &SpecFile, dir: &Path) -> Option<Self> {
        let given = |name| {
            spec.env
                .iter()
                .find_map(|(key, value)| (key == name).then_some(value.as_str()))
        };
        let bytes = match given(MEMORY_LIMIT_MB).and_then(|mb| mb.parse::<u64>().ok()) {
            Some(mb) => mb * MIB,
            None => run_limit_bytes(total_memory_bytes().ok()?),
        };
        // A worker's turn starts commands of its own. Ending all of it would lose the turn for
        // what one of them did.
        let victim = if given(TURN_VARIABLE).is_some() {
            Victim::LargestProcess
        } else {
            Victim::WholeRun
        };
        let name = format!("ignite-run-{}", dir.file_name()?.to_str()?);
        match Confinement::open(&name, bytes, victim) {
            Ok(confinement) => Some(Self { confinement, bytes }),
            Err(error) => {
                if cfg!(target_os = "linux") {
                    // Goes to the supervisor's log. A container has no user manager, and its
                    // own limit protects its host.
                    eprintln!("ignite: no memory limit for this command: {error}");
                }
                None
            }
        }
    }

    /// Makes `command` start under the limit. One that cannot be limited still starts.
    pub(super) fn admit(&self, command: &mut Command) {
        if let Err(error) = self.confinement.admit(command) {
            eprintln!("ignite: no memory limit for this command: {error}");
        }
    }

    /// Lets the limit go after the command has exited. If it ran out of memory, says so in the
    /// run directory and returns the sentence for its output. `end_rest` kills what the command
    /// left running.
    pub(super) fn finish(self, dir: &Path, end_rest: bool) -> Option<String> {
        if !self.confinement.finish(end_rest) {
            return None;
        }
        let total = total_memory_bytes().map_or(0, all_runs_limit_bytes);
        let why = format!(
            "out of memory: the system ended this command and everything it started, because it \
             reached its limit of {} MB or held the most when all of Ignite's commands reached \
             {} MB together. Make it use less memory before you run it again",
            self.bytes / MIB,
            total / MIB
        );
        let _ = fs::write(dir.join(OUT_OF_MEMORY), &why);
        Some(why)
    }
}

/// Why the run whose whole output is `output` was ended, if it ran out of memory.
pub(crate) fn out_of_memory(output: &Path) -> Option<String> {
    fs::read_to_string(output.parent()?.join(OUT_OF_MEMORY)).ok()
}
