//! Slot orders must agree at every action, including the events between actions.

use super::{CARDS, L};
use vellum_scenario::{Action, P0, Permanent, Scenario, Slots, trace, trace_with};

#[test]
fn trace_equality_includes_each_position_and_its_mana_events() {
    const BEAR: &str = "Test Bear";
    const CAST: Scenario = Scenario::new("pay for a creature")
        .hand(P0, &[BEAR])
        .permanents(P0, &[Permanent::new(L), Permanent::new(L)])
        .actions(&[Action::cast(P0, BEAR), Action::Resolve]);

    let dealt = trace(&CARDS, &CAST).unwrap();
    let mut other = trace_with(&CARDS, &CAST, Slots::Reversed).unwrap();
    assert_eq!(dealt, other);

    // The main game's depth is omitted from the oracle dump.
    other[0].subgame_depth = 1;
    assert_ne!(dealt, other);
    other[0].subgame_depth = 0;
    assert_eq!(dealt, other);

    other[1].mana[1].restricted = true;
    assert_ne!(dealt, other);
}
