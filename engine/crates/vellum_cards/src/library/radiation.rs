//! The triggered ability of rad counters ([CR 729.1]): "At the beginning of each player’s
//! precombat main phase, if that player has one or more rad counters, that player mills a number
//! of cards equal to the number of rad counters they have. For each nonland card milled this way,
//! that player loses 1 life and removes one rad counter from themselves." Contaminated Drink is
//! in every setup, since a game has the ability only when one of its cards gives rad counters.
//!
//! [CR 729.1]: https://yawgatog.com/resources/magic-rules/#R7291

use vellum_card::CounterKind::Rad;
use vellum_engine::{Seat, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Scenario};
use vellum_scenario_types::{Counters, ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const DRINK: &str = names::CONTAMINATED_DRINK;
const BEARS: &str = props::GREEN_CREATURE.card;
const ISLAND: &str = names::ISLAND;
const FIVE_LANDS: &[&str] = &[ISLAND, ISLAND, ISLAND, ISLAND, names::SWAMP];

const fn rad(count: u8) -> Counters {
    Counters { kind: Rad, count }
}

/// The top of the stack is the triggered ability of rad counters, which has no source.
const fn radiation_of(controller: Seat) -> Action {
    Action::assert(Assertion::StackObject {
        depth: 0,
        name: "Radiation",
        spell: false,
        controller,
    })
}

/// "Draw X cards, then you get half X rad counters, rounded up."
const HALF_ROUNDED_UP: &[Scenario] = &[
    Scenario::new("Contaminated Drink for 3 draws three cards and gives two rad counters")
        .battlefield(P0, FIVE_LANDS)
        .hand(P0, &[DRINK])
        .library(P0, &[ISLAND; 4])
        .actions(&[
            ME.casts(DRINK),
            ME.x(3),
            Resolve,
            ME.has_cards(Zone::Hand, 3),
            ME.player_counters(Rad, 2),
            THEM.player_counters(Rad, 0),
            // They came after the main phase began, so nothing triggers until the next one.
            stack(0),
        ]),
    Scenario::new("Contaminated Drink for 0 draws no card and gives no rad counter")
        // A third land, so that X is asked for.
        .battlefield(P0, &[ISLAND, ISLAND, names::SWAMP])
        .hand(P0, &[DRINK])
        .library(P0, &[ISLAND; 2])
        .actions(&[
            ME.casts(DRINK),
            ME.x(0),
            Resolve,
            ME.has_cards(Zone::Hand, 0),
            ME.player_counters(Rad, 0),
        ]),
];

/// The ability itself, from its trigger to the counters it removes.
const TRIGGERS: &[Scenario] = &[
    Scenario::new("Radiation mills three cards and takes a life and a counter for each nonland")
        .at(3, P0, TurnStep::Upkeep)
        .hand(P0, &[DRINK])
        .player_counters(P0, &[rad(3)])
        // The first is drawn in the draw step.
        .library(P0, &[ISLAND, BEARS, ISLAND, BEARS, ISLAND])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            stack(1),
            radiation_of(P0),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 2),
            ME.has(Zone::Graveyard, ISLAND, 1),
            ME.has_cards(Zone::Library, 1),
            ME.life(18),
            ME.player_counters(Rad, 1),
        ]),
    Scenario::new("Radiation that mills only lands takes no life and no counter")
        .at(3, P0, TurnStep::Upkeep)
        .hand(P0, &[DRINK])
        .player_counters(P0, &[rad(2)])
        .library(P0, &[ISLAND; 4])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.has(Zone::Graveyard, ISLAND, 2),
            ME.life(20),
            ME.player_counters(Rad, 2),
        ]),
    Scenario::new("Radiation mills as many cards as a short library has")
        .at(3, P0, TurnStep::Upkeep)
        .hand(P0, &[DRINK])
        .player_counters(P0, &[rad(5)])
        .library(P0, &[ISLAND, BEARS, BEARS])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.has_cards(Zone::Library, 0),
            ME.life(18),
            ME.player_counters(Rad, 3),
        ]),
    Scenario::new("Radiation triggers in the turn of the player who has the rad counters alone")
        .at(3, P0, TurnStep::Upkeep)
        .hand(P0, &[DRINK])
        .player_counters(P1, &[rad(1)])
        .library(P0, &[ISLAND, BEARS])
        .library(P1, &[ISLAND, BEARS, ISLAND])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            stack(0),
            THEM.player_counters(Rad, 1),
            advance_to(4, TurnStep::PrecombatMain),
            stack(1),
            radiation_of(P1),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.life(19),
            THEM.player_counters(Rad, 0),
            ME.life(20),
            ME.has_cards(Zone::Graveyard, 0),
        ]),
    Scenario::new("Radiation counts the rad counters its player has as it resolves")
        .at(3, P0, TurnStep::Upkeep)
        .battlefield(P0, &[ISLAND, ISLAND, names::SWAMP])
        .hand(P0, &[DRINK])
        .player_counters(P0, &[rad(1)])
        .library(P0, &[ISLAND, ISLAND, BEARS, BEARS, ISLAND])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            stack(1),
            ME.casts(DRINK),
            ME.x(1),
            Resolve,
            ME.player_counters(Rad, 2),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 2),
            ME.life(18),
            ME.player_counters(Rad, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(DRINK, HALF_ROUNDED_UP), (DRINK, TRIGGERS)];
