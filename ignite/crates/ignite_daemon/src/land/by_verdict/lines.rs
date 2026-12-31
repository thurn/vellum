//! Reply lines of a landing by verdict: how its gate was settled, and the checks that fail on
//! `staging` too.

use ignite_core::ids::{CheckName, Commit, TicketId};

use super::super::{line, short};
use super::Judged;
use crate::checks::verbs::{built_lines, gate_lines};

/// The reply lines that say how the gate was settled: the stored verdict's age, or the gate's
/// own lines and whether its verdict was stored.
pub(super) fn judged_lines(judged: &Judged, base: &Commit) -> Vec<(String, String)> {
    match judged {
        Judged::Reused { age_s, on, .. } => vec![line(
            "verdict",
            format!(
                "passed for this {} {:.0} min ago on {}{}",
                if on.is_some() { "change" } else { "tree" },
                age_s / 60.0,
                short(base),
                if on.is_some() {
                    ", before the branch was rebased"
                } else {
                    ""
                }
            ),
        )],
        Judged::Ran { gated, stored } => {
            let mut lines = built_lines(&gated.run);
            lines.extend(gate_lines(gated));
            lines.push(line("verdict", stored.clone()));
            lines
        }
    }
}

/// The reply line of a replay that resolved the conflicts in `files`.
pub(super) fn merged_line(files: &[String]) -> (String, String) {
    line(
        "merged",
        format!("kept both sides' added lines in {}", files.join(", ")),
    )
}

/// The reply line of a check whose failure on `staging` has a ticket of its own.
pub(super) fn already_fails(check: &CheckName, ticket: &TicketId) -> (String, String) {
    line(
        "known",
        format!("{check} already fails on staging ({ticket})"),
    )
}

/// The reply line of a check that does not compile at the staging commit `onto`. The tip round
/// that finds it reverts the landing that broke it, so this landing is not held back meanwhile.
/// `filed` is the note that names the ticket filed to repair it.
pub(super) fn does_not_compile(check: &CheckName, onto: &Commit, filed: &str) -> (String, String) {
    line(
        "known",
        format!(
            "{check} does not compile on staging {} either{filed}",
            short(onto)
        ),
    )
}
