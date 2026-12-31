//! A spell that does something for each of its targets, where the targets were chosen in another
//! order than it handles them.

use vellum_cards::{CARDS, names};
use vellum_scenario::prelude::{DecisionKind, ME, P0, P1, Pick, Resolve, Scenario, THEM};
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

/// Soulfire Eruption's controller orders one player's targets as it resolves, whatever order they
/// were chosen in while casting (see CR 608.2f): "the player who controls the resolving spell or
/// ability chooses the relative order of those actions." The creature is targeted first, and the
/// player named first at resolution takes the Hill Giant on top.
///
/// `XMage` takes the targets as an unordered set and Forge takes them in the order they were
/// chosen, so this lives as a native integration test rather than an oracle-checked library
/// scenario.
#[test]
fn one_players_targets_are_ordered_as_the_spell_resolves() {
    const SCENARIO: Scenario = Scenario::new("Soulfire Eruption asks the order of one's targets")
        .interaction(&[names::SOULFIRE_ERUPTION, names::HILL_GIANT])
        .battlefield(P0, &[names::MOUNTAIN; 9])
        .battlefield(P1, &[names::GRIZZLY_BEARS])
        .hand(P0, &[names::SOULFIRE_ERUPTION])
        .library(P0, &[names::HILL_GIANT, names::LLANOWAR_ELVES])
        .actions(&[
            ME.casts(names::SOULFIRE_ERUPTION),
            ME.answers(DecisionKind::TargetCount, Pick::Number { n: 2 }),
            ME.targets(names::GRIZZLY_BEARS),
            ME.targets_player(THEM),
            Resolve,
            ME.answers(DecisionKind::ChooseObject, Pick::Player { player: P1 }),
            THEM.life(16),
            THEM.controls(names::GRIZZLY_BEARS, 1),
        ]);
    if let Err(failure) = run(&CARDS, &SCENARIO) {
        panic!("{}: {failure}", SCENARIO.name);
    }
}

/// Kaboom!'s controller orders a player and their planeswalker as it resolves, whatever order they
/// were chosen in while casting (see CR 608.2f). Jace is targeted first, and the player named first
/// at resolution takes the Hill Giant on top, which leaves Jace only the Llanowar Elves' 1.
///
/// `XMage` and Forge both take the targets in the order they were chosen, so this lives as a native
/// integration test rather than an oracle-checked library scenario.
#[test]
fn kaboom_asks_the_order_of_a_player_and_their_planeswalker() {
    const SCENARIO: Scenario = Scenario::new("Kaboom! asks the order of one's targets")
        .interaction(&[names::KABOOM, names::HILL_GIANT])
        .battlefield(P0, &[names::MOUNTAIN; 5])
        .battlefield(P1, &[names::JACE_BELEREN])
        .hand(P0, &[names::KABOOM])
        .library(P0, &[names::HILL_GIANT, names::LLANOWAR_ELVES])
        .actions(&[
            ME.casts(names::KABOOM),
            ME.answers(DecisionKind::TargetCount, Pick::Number { n: 2 }),
            ME.targets(names::JACE_BELEREN),
            ME.targets_player(THEM),
            Resolve,
            ME.answers(DecisionKind::ChooseObject, Pick::Player { player: P1 }),
            THEM.life(16),
            THEM.controls(names::JACE_BELEREN, 1),
        ]);
    if let Err(failure) = run(&CARDS, &SCENARIO) {
        panic!("{}: {failure}", SCENARIO.name);
    }
}
