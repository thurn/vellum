//! Which failed cloud preflights every container made from the same image would repeat.
//!
//! On 2026-12-29 one ticket went to ten cloud containers in 58 minutes. Each found the same
//! installed package that its calibration did not allow, released the ticket and was followed by
//! another container with the same package. A failed download or a hung listing can pass in the
//! next container, but an installed version cannot, so the release says which one it was and the
//! hub stops repeating it (`dispatch_cloud_refusals.rs` in `ignite_hub`).

use ignite_core::protocol::hub::ReleaseCause;

use crate::cloud_preflight::Verdict;

/// The words with which a calibrated family's listing begins to say how the installed tools
/// differ from the calibration. The rest of its line names the versions required and found, so
/// it changes when either does.
const INCOMPATIBLE: &str = "incompatible calibration";

/// The calibrations that `verdict`'s container does not match, or `None` when its preflight
/// failed for a reason that another container may not meet, or for one in the ticket.
pub(crate) fn incompatibility(verdict: &Verdict) -> Option<String> {
    if verdict.release_cause() != ReleaseCause::CloudEnvironment {
        return None;
    }
    // A problem quotes up to two lines of the listing's output. Only the line that names the
    // calibration is the same in every container; another may hold a time or a path.
    let found: Vec<&str> = verdict
        .runtime
        .problems
        .iter()
        .flat_map(|problem| problem.split(" | "))
        .filter_map(|line| line.find(INCOMPATIBLE).map(|start| line[start..].trim()))
        .collect();
    (!found.is_empty()).then(|| found.join("; "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cloud_preflight::CheckVerdict;

    fn verdict(gate_ok: bool, problem: &str) -> Verdict {
        let check = |ok, problems| CheckVerdict {
            ok,
            summary: String::new(),
            problems,
        };
        Verdict {
            pack: check(true, Vec::new()),
            gate: check(gate_ok, Vec::new()),
            runtime: check(false, vec![problem.to_owned()]),
        }
    }

    #[test]
    fn only_the_calibration_line_identifies_an_incompatible_container() {
        let problem = |took: &str, found: &str| {
            format!(
                "meter: no calibration digest (synced in {took} | setup: incompatible \
                 calibration for verifier cloud: tool (required 2, observed {found}))"
            )
        };
        let of = |took, found| incompatibility(&verdict(true, &problem(took, found)));
        assert!(of("3 ms", "1").unwrap().starts_with(INCOMPATIBLE));
        assert_eq!(of("3 ms", "1"), of("9 ms", "1"));
        assert_ne!(of("3 ms", "1"), of("3 ms", "3"));
        // The ticket itself cannot run in the cloud, whatever the container holds.
        assert_eq!(
            incompatibility(&verdict(false, &problem("3 ms", "1"))),
            None
        );
    }

    #[test]
    fn a_failure_another_container_may_not_meet_names_no_calibration() {
        for problem in [
            "meter: runtime probe hung",
            "meter: py-env failed to build (error: no network)",
            "meter: no calibration digest (setup: cannot start the guest)",
        ] {
            assert_eq!(incompatibility(&verdict(true, problem)), None, "{problem}");
        }
    }
}
