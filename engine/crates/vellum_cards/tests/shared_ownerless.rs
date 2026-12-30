//! Questions about cards in a shared library or graveyard, which have no owner there.

use vellum_cards::{CARDS, names};
use vellum_scenario::Live;
use vellum_scenario::prelude::{
    DecisionKind, ME, P0, P1, Resolve, Scenario, THEM, TurnStep, Zone, advance_to,
};
use vellum_scenario::run;

/// Teferi's Puzzle Box has "that player" put their hand on the bottom of their library in any
/// order. The cards have no owner once they are in a shared library, but the player who held
/// them is still the one who orders them, not the Box's controller, who never saw them.
#[test]
fn a_player_orders_the_hand_they_put_into_the_shared_library() {
    let scenario = Scenario::new("Teferi's Puzzle Box in a shared-deck game")
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::TEFERIS_PUZZLE_BOX])
        .hand(P1, &[names::ISLAND, names::FOREST])
        .shared_library(&[
            names::PLAINS,
            names::MOUNTAIN,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
        ]);
    let mut game = Live::new(&CARDS, &scenario).unwrap();
    game.act(advance_to(2, TurnStep::Draw)).unwrap();
    game.act(Resolve).unwrap();
    // P1 drew the Plains for the turn, so they hold three different cards.
    game.act(THEM.chooses(DecisionKind::ChooseObject, names::FOREST))
        .unwrap();
    game.act(THEM.chooses(DecisionKind::ChooseObject, names::ISLAND))
        .unwrap();
    let library: Vec<_> = (game.state().library_cards_from_top(P1))
        .map(|slot| game.name(slot))
        .collect();
    assert!(library.ends_with(&[names::FOREST, names::ISLAND, names::PLAINS]));
}

/// A card in the shared graveyard is nobody's, so a rule about what can't be targeted, which
/// also asks whether an effect restricts each candidate, must not ask who controls it.
#[test]
fn a_card_in_the_shared_graveyard_is_targeted_beside_a_rule_against_targeting() {
    const BEARS: &str = names::GRIZZLY_BEARS;
    const SCENARIO: Scenario = Scenario::new("Raise Dead beside Shanna in a shared-deck game")
        .hand(P0, &[names::RAISE_DEAD])
        .battlefield(P0, &[names::SWAMP])
        .battlefield(P1, &[names::SHANNA_SISAYS_LEGACY])
        .shared_graveyard(&[BEARS])
        .actions(&[
            ME.casts(names::RAISE_DEAD),
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
        ]);

    run(&CARDS, &SCENARIO).unwrap();
}

/// Dual Strike's card is nobody's in the shared graveyard while the ability it delayed waits.
/// Reading the mana value its filter names must take "you" from that ability, not the card.
#[test]
fn a_delayed_cast_trigger_reads_its_amount_after_its_card_reached_the_shared_graveyard() {
    const SCENARIO: Scenario = Scenario::new("Dual Strike in a shared-deck game")
        .hand(P0, &[names::DUAL_STRIKE, names::LIGHTNING_BOLT])
        .battlefield(P0, &[names::MOUNTAIN; 3])
        .shared_library(&[names::PLAINS])
        .actions(&[
            ME.casts(names::DUAL_STRIKE),
            Resolve,
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(14),
        ]);

    run(&CARDS, &SCENARIO).unwrap();
}
