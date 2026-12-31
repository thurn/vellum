//! Formatting helpers for gate check verdicts and failure output.

use std::path::Path;

use ignite_core::ids::CheckName;
use ignite_core::protocol::Outcome;

use super::CheckVerdict;
use crate::checks::{CheckRun, Failure};

/// The lines of a failure's output a regression ticket keeps, as the hub keeps them.
const OUTPUT_LINES: usize = 40;

/// An incomplete verdict for `check` whose output is `reason`.
pub(super) fn unfinished(check: &CheckName, reason: String) -> CheckVerdict {
    CheckVerdict {
        check: check.clone(),
        outcome: Outcome::Incomplete,
        absent: false,
        failed_key: None,
        platform: None,
        inputs: Vec::new(),
        comparison_patterns: None,
        output: reason,
        build_failed: false,
        compile_errors: std::collections::BTreeSet::new(),
        seen_at: None,
        took_ms: 0,
    }
}

/// The verdict for `check` when the tree it was to run in does not have it.
pub(super) fn absent_from_tree(check: &CheckName) -> CheckVerdict {
    CheckVerdict {
        absent: true,
        ..unfinished(check, "the tree does not have this check".to_owned())
    }
}

/// Why `family` gave its checks no verdict in `run`: its listing failed, with the end of the
/// listing's output, or the build its listing needs failed. `None` when neither happened, as
/// for a check the tree's manifests no longer declare.
pub(in crate::land) fn family_fault(run: &CheckRun, family: &str) -> Option<String> {
    if let Some((_, output)) = run.incomplete_families.iter().find(|(f, _)| f == family) {
        let mut lines = vec![format!("listing the {family} checks failed")];
        lines.extend(output_tail(output));
        return Some(lines.join("\n"));
    }
    run.listing_build_failures
        .iter()
        .find(|failure| failure.family == family)
        .map(|failure| {
            format!(
                "listing the {family} checks needs {}, whose build failed",
                failure.product
            )
        })
}

/// The last [`OUTPUT_LINES`] lines of the file at `path`, or none when it cannot be read.
pub(super) fn output_tail(path: impl AsRef<Path>) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let all: Vec<&str> = text.lines().collect();
    let start = all.len().saturating_sub(OUTPUT_LINES);
    all[start..].iter().map(|line| (*line).to_owned()).collect()
}

/// The lines of a regression ticket's output a failure gives: where it failed, its message,
/// and the end of the file that holds its whole output, when that can be read.
pub(in crate::land) fn failure_text(failure: &Failure) -> String {
    let mut lines: Vec<String> = failure.at.iter().chain(&failure.message).cloned().collect();
    if let Some(path) = &failure.output {
        lines.extend(output_tail(path));
    }
    lines.join("\n")
}

/// The end of each failed build's output in `run`, under the product's name.
pub(in crate::land) fn build_failure_text(run: &CheckRun) -> String {
    let mut lines = Vec::new();
    for (product, output) in &run.build_failures {
        lines.push(format!("the build of {product} failed:"));
        lines.extend(output_tail(output));
    }
    lines.join("\n")
}
