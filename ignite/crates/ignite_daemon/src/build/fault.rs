//! Whether a failed build is the machine's fault, read from the build's output file.

use std::fs;
use std::path::Path;

use super::repair;
use crate::supervise::ResultFile;

/// Whether the machine, and not the source, failed the build whose output is the file `output`:
/// the build never started, it was ended from outside, or its disk or memory ran out. The same
/// inputs may build on the next try, so no change to the repository can fix it.
///
/// An error with a compiler's code (`error[E0308]`) is always the source's, even when the lines
/// it quotes contain the words of a machine fault. An output that cannot be read proves nothing,
/// so it counts as the source's fault and is still reported.
pub(crate) fn failed_by_machine(output: &Path) -> bool {
    if ResultFile::ended_from_outside(output) {
        return true;
    }
    let Ok(text) = fs::read_to_string(output) else {
        return false;
    };
    let compiler_error = text
        .lines()
        .any(|line| line.trim_start().starts_with("error[E"));
    text.starts_with(super::NOT_STARTED) || (repair::machine_fault(&text) && !compiler_error)
}

#[cfg(test)]
#[path = "fault_tests.rs"]
mod tests;
