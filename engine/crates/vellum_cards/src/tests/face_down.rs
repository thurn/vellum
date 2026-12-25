//! Who knows a card that was cloaked from a look, exiled face down or turned face up in exile. The oracles compare no
//! knowledge, so these are tests here and not scenarios of the rules library.

use vellum_engine::{Seat, Slot, State, TurnStep, Zone};
use vellum_scenario::prelude::{ME, Resolve, THEM, advance_to};
use vellum_scenario::{P0, P1, Permanent, Scenario};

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

/// The Creation of Avacyn's first chapter lets only the searcher see the card it exiles
/// ([CR 406.3]): "that player may continue to look at that card until it leaves the exile zone".
/// Once its second chapter has turned the card face up, every player sees it.
///
/// [CR 406.3]: https://yawgatog.com/resources/magic-rules/#R4063
#[test]
fn every_player_knows_the_card_the_creation_of_avacyn_turned_up() {
    const SAGA: Scenario = Scenario::setup()
        .battlefield(P0, &[names::SWAMP; 3])
        .hand(P0, &[names::THE_CREATION_OF_AVACYN])
        .library(P0, &[CREATURE, names::PLAINS, names::PLAINS])
        .library(P1, &[names::PLAINS; 2]);
    const FOUND: Scenario = SAGA
        .titled("The Creation of Avacyn exiles a card only its controller sees")
        .actions(&[
            ME.casts(names::THE_CREATION_OF_AVACYN),
            Resolve,
            Resolve,
            ME.picks(CREATURE),
            THEM.passes(),
        ]);
    const TURNED_UP: Scenario = SAGA
        .titled("The Creation of Avacyn turns up a card every player sees")
        .actions(&[
            ME.casts(names::THE_CREATION_OF_AVACYN),
            Resolve,
            Resolve,
            ME.picks(CREATURE),
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.passes(),
        ]);
    let s = before_the_last_action(&FOUND);
    assert_eq!(known(&s, &in_zone(&s, Zone::Exile)), [(true, false)]);
    let s = before_the_last_action(&TURNED_UP);
    assert_eq!(known(&s, &in_zone(&s, Zone::Exile)), [(true, true)]);
}

/// Proliferate puts the second lore counter on The Creation of Avacyn while its first chapter
/// ability waits, so the card which that ability exiles is still face down as the third chapter
/// puts the exiled cards onto the battlefield. It is an instant card ([CR 400.4a]): "If an instant
/// or sorcery card would enter the battlefield, it remains in its previous zone." `XMage` can't
/// play the scenario, and Forge does not put the instant into the hand, so it is no scenario of
/// the rules library.
///
/// [CR 400.4a]: https://yawgatog.com/resources/magic-rules/#R4004a
#[test]
fn a_face_down_instant_stays_off_the_battlefield() {
    const SCENARIO: Scenario =
        Scenario::new("The Creation of Avacyn keeps a face-down instant off the battlefield")
            .interaction(&[
                names::LIGHTNING_BOLT,
                names::STRIONIC_RESONATOR,
                names::VOLT_CHARGE,
            ])
            .battlefield(P0, &[names::SWAMP; 5])
            .permanents(
                P0,
                &[
                    Permanent::new(names::MOUNTAIN),
                    Permanent::new(names::MOUNTAIN),
                    Permanent::new(names::MOUNTAIN),
                    Permanent::new(names::STRIONIC_RESONATOR),
                ],
            )
            .hand(P0, &[names::THE_CREATION_OF_AVACYN, names::VOLT_CHARGE])
            .library(
                P0,
                &[
                    CREATURE,
                    names::LIGHTNING_BOLT,
                    names::PLAINS,
                    names::PLAINS,
                ],
            )
            .library(P1, &[names::PLAINS; 4])
            .actions(&[
                ME.casts(names::THE_CREATION_OF_AVACYN),
                Resolve,
                ME.activates(names::STRIONIC_RESONATOR, 0),
                Resolve,
                Resolve,
                ME.picks(CREATURE),
                ME.casts(names::VOLT_CHARGE),
                ME.targets_player(THEM),
                Resolve,
                ME.picks_up_to(names::THE_CREATION_OF_AVACYN),
                Resolve,
                ME.life(18),
                Resolve,
                ME.picks(names::LIGHTNING_BOLT),
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.yes(),
                ME.controls(CREATURE, 1),
                ME.has(Zone::Hand, names::LIGHTNING_BOLT, 1),
            ]);
    vellum_scenario::visit(&CARDS, &SCENARIO, |_, _, _| ()).unwrap();
}
