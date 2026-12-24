//! Who knows a card that was cloaked from a look or exiled face down. The oracles compare no
//! knowledge, so these are tests here and not scenarios of the rules library.

use vellum_engine::{Seat, Slot, State, TurnStep, Zone};
use vellum_scenario::prelude::{ME, Resolve, THEM, advance_to};
use vellum_scenario::{P0, P1, Scenario};

use crate::{CARDS, names, props};

const CREATURE: &str = props::GREEN_CREATURE.card;

/// The state as the last action of `scenario` begins, a pass of priority after what it shows.
fn before_the_last_action(scenario: &Scenario) -> State {
    let mut last = None;
    vellum_scenario::visit(&CARDS, scenario, |_, s, _| last = Some(*s)).unwrap();
    last.expect("an action")
}

fn in_zone(s: &State, zone: Zone) -> Vec<Slot> {
    s.in_zone(zone).fold(Vec::new(), |mut slots, slot| {
        slots.push(slot);
        slots
    })
}

/// Each player who knows each of `cards`, as (you, your opponent).
fn known(s: &State, cards: &[Slot]) -> Vec<(bool, bool)> {
    (cards.iter())
        .map(|&card| (s.knows(Seat::P0, card), s.knows(Seat::P1, card)))
        .collect()
}

/// Connecting the Dots says "You can't look at it." ([CR 406.3]): "Cards “exiled face down” can’t
/// be examined by any player except when instructions allow it."
///
/// [CR 406.3]: https://yawgatog.com/resources/magic-rules/#R4063
#[test]
fn no_player_knows_a_card_connecting_the_dots_exiled() {
    const SCENARIO: Scenario = Scenario::new("Connecting the Dots exiles a card no player sees")
        .battlefield(P0, &[names::CONNECTING_THE_DOTS, CREATURE])
        .library(P0, &[names::PLAINS, names::ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CREATURE),
            Resolve,
            ME.passes(),
        ]);
    let s = before_the_last_action(&SCENARIO);
    assert_eq!(known(&s, &in_zone(&s, Zone::Exile)), [(false, false)]);
}

/// Only the caster of Outrageous Robbery may look at the cards it exiled, not the opponent whose
/// library they came from.
#[test]
fn only_its_caster_knows_the_cards_outrageous_robbery_exiled() {
    const SCENARIO: Scenario =
        Scenario::new("Outrageous Robbery exiles two cards only its caster sees")
            .battlefield(P0, &[names::SWAMP; 4])
            .hand(P0, &[names::OUTRAGEOUS_ROBBERY])
            .library(P1, &[CREATURE, names::ISLAND, names::PLAINS])
            .actions(&[
                ME.casts(names::OUTRAGEOUS_ROBBERY),
                ME.x(2),
                Resolve,
                ME.passes(),
            ]);
    let s = before_the_last_action(&SCENARIO);
    let exiled = in_zone(&s, Zone::Exile);
    assert_eq!(known(&s, &exiled), [(true, false); 2]);
}

/// A player who looked at cards and cloaked two may look at those, and no one else saw them.
#[test]
fn only_their_controller_knows_the_cards_cloaked_from_a_look() {
    const SCENARIO: Scenario =
        Scenario::new("Hide in Plain Sight cloaks two cards only their controller sees")
            .battlefield(P0, &[names::FOREST; 4])
            .hand(P0, &[names::HIDE_IN_PLAIN_SIGHT])
            .library(P0, &[CREATURE, names::PLAINS, names::ISLAND])
            .actions(&[
                ME.casts(names::HIDE_IN_PLAIN_SIGHT),
                Resolve,
                ME.picks(CREATURE),
                ME.picks(names::PLAINS),
                THEM.passes(),
            ]);
    let s = before_the_last_action(&SCENARIO);
    let cloaked: Vec<Slot> = (s.battlefield().iter().copied())
        .filter(|&slot| s.object(slot).face().is_face_down())
        .collect();
    assert_eq!(known(&s, &cloaked), [(true, false); 2]);
}
