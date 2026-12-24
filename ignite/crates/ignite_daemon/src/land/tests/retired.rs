//! Retiring a deleted check whose family the landing's gate listed only in part.

use ignite_core::protocol::client::Exit;

use super::more::{land_with_args, regression_with_an_off_check};

/// The gate of a family that is costly to list reads only the files the change edits, which
/// cannot show that a check is gone, so the landing lists the family whole to retire one.
#[test]
fn a_landing_lists_a_family_whole_to_retire_a_check_its_gate_did_not_look_for() {
    let world = regression_with_an_off_check(&["unit:deleted"]);
    *world.gate.edited_only.lock().unwrap() = vec!["unit"];

    let reply = land_with_args(&world, &["--retire-check", "unit:deleted"]);

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let landings = world.landings();
    assert_eq!(landings.len(), 1);
    assert_eq!(landings[0].switch_on, vec!["unit:a".parse().unwrap()]);
    assert_eq!(landings[0].retire, vec!["unit:deleted".parse().unwrap()]);
}
