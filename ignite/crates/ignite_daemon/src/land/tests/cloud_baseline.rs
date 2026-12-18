//! A cloud landing whose gate failure fails at the tip in its container too, and the hub's
//! answer to its baseline report: a fleet verification to wait for, a regression filed for the
//! check, or a fleet pass at the same tip, which leaves only the fleet able to judge the change.

use std::collections::VecDeque;

use ignite_core::protocol::client::Exit;
use ignite_core::protocol::hub::BaselineResolution;

use super::base::broken;

#[test]
fn a_cloud_landing_retries_the_gate_after_the_fleet_confirms_its_baseline() {
    let world = broken("b.txt", "broken");
    world.git.land_other(&[("b.txt", "broken")]);
    let baseline = world.git.tip_now();
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    *world.hub.cloud_baselines.lock().unwrap() = Some(
        [
            BaselineResolution::Verification {
                ticket: "Tverify".parse().unwrap(),
            },
            BaselineResolution::Repair {
                ticket: "Trepair".parse().unwrap(),
            },
        ]
        .into(),
    );

    let pending = world.land_as("tree-01", "local_a");
    assert_eq!(pending.exit, Exit::CheckFailed, "{}", pending.text);
    assert!(
        pending
            .text
            .contains("fleet verification is tracked in Tverify"),
        "{}",
        pending.text
    );
    assert!(
        pending
            .text
            .contains("next     ignite release --hold-until Tverify -m \"<note>\""),
        "{}",
        pending.text
    );
    assert!(world.git.pushes().is_empty());

    let passed = world.land_as("tree-01", "local_a");
    assert_eq!(passed.exit, Exit::Success, "{}", passed.text);
    assert!(
        passed.text.contains("unit:both (Trepair)"),
        "{}",
        passed.text
    );
    let reports = world.hub.baseline_reports.lock().unwrap();
    assert_eq!(reports.len(), 2);
    assert_eq!(reports[0], reports[1]);
    assert_eq!(reports[0].baseline, baseline);
    assert_eq!(reports[0].key.check.as_str(), "unit:both");
    assert_ne!(reports[0].key.hash, reports[0].candidate_hash);
    assert_eq!(world.git.pushes().len(), 1);
}

#[test]
fn a_cloud_landing_keeps_candidate_only_failures_in_the_gate() {
    let world = broken("a.txt", "broken");
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "broken")]);
    *world.hub.cloud_baselines.lock().unwrap() = Some(VecDeque::new());

    let failed = world.land_as("tree-01", "local_a");
    assert_eq!(failed.exit, Exit::CheckFailed, "{}", failed.text);
    assert!(
        failed.text.contains("the failure is this change's"),
        "{}",
        failed.text
    );
    assert!(world.hub.baseline_reports.lock().unwrap().is_empty());
    assert!(world.git.pushes().is_empty());
}

#[test]
fn a_cloud_landing_sends_a_failure_the_fleet_passes_at_the_tip_to_the_fleet() {
    let world = broken("b.txt", "broken");
    world.git.land_other(&[("b.txt", "broken")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    *world.hub.cloud_baselines.lock().unwrap() = Some([BaselineResolution::Passed].into());

    let refused = world.land_as("tree-01", "local_a");
    assert_eq!(refused.exit, Exit::CheckFailed, "{}", refused.text);
    assert!(
        !refused.text.contains("the failure is this change's"),
        "{}",
        refused.text
    );
    assert!(
        refused
            .text
            .contains("unit:both fails at staging") && refused.text.contains("in this container too"),
        "{}",
        refused.text
    );
    assert!(
        refused
            .text
            .contains("next     ignite release --needs fleet -m \"<note>\""),
        "{}",
        refused.text
    );
    assert_eq!(world.hub.baseline_reports.lock().unwrap().len(), 1);
    assert!(world.git.pushes().is_empty());
}
