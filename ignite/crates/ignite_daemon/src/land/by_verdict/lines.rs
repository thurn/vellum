//! The reply lines of a landing by verdict that say how its gate was settled.

use ignite_core::ids::Commit;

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
