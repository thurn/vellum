//! A scenario may record a revealed companion only where the pregame question would have
//! offered it ([CR 103.2b](https://yawgatog.com/resources/magic-rules/#R1032b)): "A player may
//! reveal no more than one card this way, and they may do so only if their deck fulfills the
//! condition of that card’s companion ability."
//!
//! A card scenario can't show a refusal, since the setup itself fails, so this test runs the
//! scenario and reads the failure.

use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::GameFormat;

use crate::{CARDS, names, props};

/// Lurrus of the Dream-Den revealed, with a three-mana creature card in the library.
const THREE_MANA_PERMANENT: Scenario =
    Scenario::new("Lurrus can't be revealed from a deck with a three-mana permanent")
        .sideboard(P0, &[names::LURRUS_OF_THE_DREAM_DEN])
        .companion(P0, names::LURRUS_OF_THE_DREAM_DEN)
        .battlefield(P0, &[names::PLAINS, names::PLAINS, names::PLAINS])
        .library(P0, &[props::FLIER.card])
        .actions(&[Action::Companion { player: P0 }]);

#[test]
fn a_deck_that_fails_the_condition_may_not_reveal_its_companion() {
    let failure = vellum_scenario::run(&CARDS, &THREE_MANA_PERMANENT).unwrap_err();
    assert_eq!(failure.action, None, "{failure}");
    assert!(
        failure
            .message
            .contains("not a companion this deck may reveal"),
        "{failure}"
    );
    // The same deck with the creature card in the sideboard may reveal it: the condition
    // reads the starting deck alone.
    let sideboarded = THREE_MANA_PERMANENT
        .library(P0, &[names::PLAINS])
        .sideboard(P0, &[names::LURRUS_OF_THE_DREAM_DEN, props::FLIER.card]);
    vellum_scenario::run(&CARDS, &sideboarded).unwrap_or_else(|e| panic!("{e}"));
}

/// A Commander deck led by a three-mana creature, which the condition reads as part of the deck
/// (CR 903.5a).
const THREE_MANA_COMMANDER: Scenario =
    Scenario::new("Lurrus can't be revealed with a three-mana commander")
        .format(GameFormat::Commander)
        .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
        .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
        .sideboard(P0, &[names::LURRUS_OF_THE_DREAM_DEN])
        .companion(P0, names::LURRUS_OF_THE_DREAM_DEN);

#[test]
fn the_commander_must_fulfill_the_companion_condition_too() {
    let failure = vellum_scenario::run(&CARDS, &THREE_MANA_COMMANDER).unwrap_err();
    assert!(
        failure
            .message
            .contains("not a companion this deck may reveal"),
        "{failure}"
    );
}

#[test]
fn a_commander_seats_outside_card_must_be_a_companion() {
    let sideboarded = THREE_MANA_COMMANDER.sideboard(P0, &[names::LIGHTNING_BOLT]);
    let failure = vellum_scenario::run(&CARDS, &sideboarded).unwrap_err();
    assert!(failure.message.contains("NotCompanion"), "{failure}");
}
