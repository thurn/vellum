//! Questions about cards in a shared library or graveyard, which have no owner there.

use vellum_cards::{CARDS, names};
use vellum_engine::card::{Castings, FaceIx};
use vellum_scenario::Live;
use vellum_scenario::prelude::{
    Action, Assertion, DecisionKind, ME, P0, P1, Resolve, Scenario, THEM, TurnStep, Zone, advance_to,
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

/// Aetherspouts puts each attacking creature on the top or bottom of "their library", the
/// shared one here. P0 held both attackers, so P0 orders them, not the caster.
#[test]
fn a_player_orders_the_creatures_aetherspouts_put_into_the_shared_library() {
    const BEARS: &str = names::GRIZZLY_BEARS;
    const GIANT: &str = names::HILL_GIANT;
    const SCENARIO: Scenario = Scenario::new("Aetherspouts in a shared-deck game")
        .battlefield(P0, &[BEARS, GIANT])
        .battlefield(P1, &[names::ISLAND; 5])
        .hand(P1, &[names::AETHERSPOUTS])
        .shared_library(&[names::PLAINS])
        .actions(&[
            THEM.passes(),
            THEM.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(GIANT),
            THEM.casts(names::AETHERSPOUTS),
            Resolve,
            ME.no(),
            ME.no(),
            ME.picks(GIANT),
            // The next turn has begun by now, and its player drew the Plains.
            ME.library_top(&[GIANT, BEARS]),
        ]);

    run(&CARDS, &SCENARIO).unwrap();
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

/// Osteomancer Adept's permission has two ways to pay, to exile three cards or to sacrifice a
/// Food. A shared-deck game's one library may hold other cards that ask for a cost of their own
/// beside a spell's others, so the game table needs room for all of them at once.
#[test]
fn osteomancer_adept_shares_a_deck_with_other_cards_that_add_a_cost_to_a_cast() {
    const SCENARIO: Scenario = Scenario::new("Osteomancer Adept in a shared-deck game")
        .battlefield(
            P0,
            &[names::OSTEOMANCER_ADEPT, names::FOREST, names::FOREST],
        )
        .shared_graveyard(&[
            names::GRIZZLY_BEARS,
            names::PLAINS,
            names::PLAINS,
            names::PLAINS,
        ])
        .shared_library(&[
            names::MAESTROS_ASCENDANCY,
            names::FALCO_SPARA_PACTWEAVER,
            names::INTO_THE_PIT,
        ])
        .actions(&[
            ME.activates(names::OSTEOMANCER_ADEPT, 0),
            Resolve,
            // The way numbered 0 exiles three cards; there is no Food to sacrifice.
            Action::Cast {
                player: P0,
                card: names::GRIZZLY_BEARS,
                face: FaceIx::FRONT,
                costs: Castings::NONE.with_added_way(0),
            },
            ME.has_cards(Zone::Exile, 3),
        ]);

    run(&CARDS, &SCENARIO).unwrap();
}

/// Thieving Varmint's mana is only for spells its controller doesn't own. A card in the shared
/// graveyard has no owner until it is cast, and then the caster owns it, so that mana can't help
/// pay for its flashback and the cast is not offered. The Forest in hand gives P1 priority.
#[test]
fn mana_for_spells_you_dont_own_does_not_offer_a_card_from_the_shared_graveyard() {
    const SCENARIO: Scenario = Scenario::new("Thieving Varmint and a shared graveyard")
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[names::THIEVING_VARMINT, names::ISLAND])
        .hand(P1, &[names::FOREST])
        .shared_library(&[names::PLAINS])
        .shared_graveyard(&[names::THINK_TWICE])
        .actions(&[Action::Assert {
            assertion: Assertion::CastAvailable {
                player: P1,
                zone: Zone::Graveyard,
                card: names::THINK_TWICE,
                available: false,
            },
        }]);

    run(&CARDS, &SCENARIO).unwrap();
}

#[test]
fn tmp_tbsew_cast() {
    const SCENARIO: Scenario = Scenario::new("tmp")
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[names::THIEVING_VARMINT, names::ISLAND])
        .hand(P1, &[names::FOREST])
        .shared_library(&[names::PLAINS])
        .shared_graveyard(&[names::THINK_TWICE])
        .actions(&[
            Action::Cast {
                player: P1,
                card: names::THINK_TWICE,
                face: FaceIx::FRONT,
                costs: Castings::FLASHBACK,
            },
            Resolve,
        ]);

    run(&CARDS, &SCENARIO).unwrap();
}
