//! A spell that does something for each of its targets, where the targets were chosen in another
//! order than the players take turns.

use vellum_cards::{CARDS, names};
use vellum_scenario::prelude::{DecisionKind, ME, P0, Pick, Resolve, Scenario, THEM};
use vellum_scenario::run;

/// Kaboom!'s controller names the other player first, and still does theirs first, as the active
/// player (see CR 608.2f): "APNAP order is used to make the primary determination of the order of
/// those actions."
///
/// `XMage` and Forge both take the targets in the order they were chosen, so this lives as a
/// native integration test rather than an oracle-checked library scenario.
#[test]
fn a_loop_over_targets_follows_turn_order() {
    const SCENARIO: Scenario = Scenario::new("Kaboom! starts with the active player")
        .interaction(&[names::KABOOM, names::LLANOWAR_ELVES])
        .battlefield(P0, &[names::MOUNTAIN; 5])
        .hand(P0, &[names::KABOOM])
        .library(
            P0,
            &[names::GRIZZLY_BEARS, names::MOUNTAIN, names::LLANOWAR_ELVES],
        )
        .actions(&[
            ME.casts(names::KABOOM),
            ME.answers(DecisionKind::TargetCount, Pick::Number { n: 2 }),
            ME.targets_player(THEM),
            Resolve,
            ME.chooses(DecisionKind::ChooseObject, names::MOUNTAIN),
            ME.life(18),
            THEM.life(19),
        ]);
    if let Err(failure) = run(&CARDS, &SCENARIO) {
        panic!("{}: {failure}", SCENARIO.name);
    }
}
