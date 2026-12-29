//! What cards say of the cards in graveyards that were milled this turn
//! ([`vellum_card::GraveArrival::Milled`]).
//!
//! [CR 701.17a](https://yawgatog.com/resources/magic-rules/#R70117a): "For a player to mill a number
//! of cards, that player puts that many cards from the top of their library into their graveyard."
//! [CR 400.7](https://yawgatog.com/resources/magic-rules/#R4007): "An object that moves from one zone
//! to another becomes a new object with no memory of, or relation to, its previous existence."

use vellum_card::{Colors, CounterKind, Subtype};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const RAUL: &str = names::RAUL_TROUBLE_SHOOTER;
const TATO: &str = names::TATO_FARMER;
const MASTER: &str = names::THE_MASTER_TRANSCENDENT;
/// "Mill two cards. Draw a card." {U}
const NOTE: &str = names::MENTAL_NOTE;
/// "Target player mills two cards. Draw a card." {U}
const SCOUR: &str = names::THOUGHT_SCOUR;
/// "Surveil 1. Draw a card." {U}
const CONSIDER: &str = names::CONSIDER;
/// "Return target creature card from your graveyard to your hand." {B}
const RAISE: &str = names::RAISE_DEAD;
/// "Draw two cards, then discard two cards." {U}
const STUDY: &str = names::CAREFUL_STUDY;
/// A creature for {0}.
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const BEARS: &str = names::GRIZZLY_BEARS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;

/// Whether player 0 is offered a cast of the {0} creature from a graveyard.
const fn castable(available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Graveyard,
        card: THOPTER,
        available,
    })
}

const RAUL_SCENARIOS: &[Scenario] = &[
    Scenario::new("Raul casts one of two spells milled this turn, and neither on a later turn")
        .interaction(&[NOTE])
        // Raul can't attack yet, so that no turn asks whether it does.
        .permanents(P0, &[Permanent::new(RAUL).sick(), Permanent::new(ISLAND)])
        .hand(P0, &[NOTE, ISLAND])
        .library(P0, &[THOPTER, THOPTER, ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.casts(NOTE),
            Resolve,
            castable(true),
            ME.casts(THOPTER),
            Resolve,
            ME.controls(THOPTER, 1),
            castable(false),
            advance_to(3, TurnStep::PrecombatMain),
            castable(false),
        ]),
    Scenario::new("Raul casts a milled instant for its mana cost")
        .interaction(&[NOTE])
        .battlefield(P0, &[RAUL, ISLAND, ISLAND])
        .hand(P0, &[NOTE, ISLAND])
        .library(P0, &[NOTE, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            // The second Mental Note is the one that the first milled.
            ME.casts(NOTE),
            Resolve,
            ME.casts(NOTE),
            Resolve,
            ME.tapped(ISLAND, 2),
            ME.has_cards(Zone::Library, 0),
        ]),
    Scenario::new("Raul does not cast a card that surveil put into the graveyard")
        .interaction(&[CONSIDER])
        .battlefield(P0, &[RAUL, ISLAND])
        .hand(P0, &[CONSIDER, ISLAND])
        .library(P0, &[THOPTER, ISLAND, ISLAND])
        .actions(&[
            ME.casts(CONSIDER),
            Resolve,
            ME.picks_up_to(THOPTER),
            ME.has(Zone::Graveyard, THOPTER, 1),
            castable(false),
        ]),
    Scenario::new("Raul does not cast a milled card that was in a hand since")
        .interaction(&[NOTE, RAISE, STUDY])
        .battlefield(P0, &[RAUL, ISLAND, ISLAND, SWAMP])
        .hand(P0, &[NOTE, RAISE, STUDY])
        .library(P0, &[THOPTER, SWAMP, ISLAND, MOUNTAIN, MOUNTAIN, ISLAND])
        .actions(&[
            ME.casts(NOTE),
            Resolve,
            castable(true),
            ME.casts(RAISE),
            Resolve,
            ME.casts(STUDY),
            Resolve,
            ME.picks(THOPTER),
            ME.picks(MOUNTAIN),
            ME.has(Zone::Graveyard, THOPTER, 1),
            castable(false),
        ]),
    Scenario::new("Raul does not cast a card milled into an opponent's graveyard")
        .interaction(&[SCOUR])
        .battlefield(P0, &[RAUL, ISLAND])
        .hand(P0, &[SCOUR, ISLAND])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[THOPTER, ISLAND, ISLAND])
        .actions(&[
            ME.casts(SCOUR),
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Graveyard, THOPTER, 1),
            castable(false),
        ]),
];

const TATO_SCENARIOS: &[Scenario] = &[
    Scenario::new("Tato Farmer takes the milled land of the second of two opponents, tapped")
        .seats(3)
        .interaction(&[SCOUR])
        .battlefield(P0, &[TATO, ISLAND, ISLAND])
        .hand(P0, &[SCOUR, SCOUR])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[FOREST, FOREST, ISLAND])
        .library(P2, &[SWAMP, MOUNTAIN, ISLAND])
        .actions(&[
            ME.casts(SCOUR),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(SCOUR),
            ME.targets_player(Player(P2)),
            Resolve,
            ME.activates(TATO, 1),
            ME.targets(SWAMP),
            Resolve,
            ME.tapped(SWAMP, 1),
            // The land that entered triggers landfall.
            Resolve,
            ME.yes(),
            ME.player_counters(CounterKind::Rad, 2),
            THEM.has(Zone::Graveyard, FOREST, 2),
            Player(P2).has(Zone::Graveyard, SWAMP, 0),
        ]),
    Scenario::new("Tato Farmer cannot target a land that surveil put into the graveyard")
        .interaction(&[CONSIDER])
        .battlefield(P0, &[TATO, ISLAND])
        .hand(P0, &[CONSIDER, ISLAND])
        .library(P0, &[FOREST, ISLAND, ISLAND])
        .actions(&[
            ME.casts(CONSIDER),
            Resolve,
            ME.picks_up_to(FOREST),
            ME.has(Zone::Graveyard, FOREST, 1),
            ME.can_activate(TATO, false),
        ]),
    Scenario::new("Tato Farmer cannot target a land milled on an earlier turn")
        .interaction(&[NOTE])
        .battlefield(P0, &[TATO, ISLAND])
        .hand(P0, &[NOTE, ISLAND])
        .library(P0, &[FOREST, MOUNTAIN, ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.casts(NOTE),
            Resolve,
            ME.can_activate(TATO, true),
            ME.activates(TATO, 1),
            ME.targets(FOREST),
            Resolve,
            Resolve,
            ME.no(),
            ME.player_counters(CounterKind::Rad, 0),
            ME.has(Zone::Graveyard, MOUNTAIN, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.can_activate(TATO, false),
        ]),
];

const MASTER_SCENARIOS: &[Scenario] = &[
    Scenario::new("The Master takes an opponent's milled creature as a green 3/3 Mutant alone")
        .interaction(&[SCOUR])
        .battlefield(P0, &[MASTER, ISLAND])
        .hand(P0, &[SCOUR])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[THOPTER, FOREST, ISLAND])
        .actions(&[
            ME.casts(SCOUR),
            ME.targets_player(THEM),
            Resolve,
            ME.activates(MASTER, 1),
            // The one legal target is chosen without asking.
            Resolve,
            ME.controls(THOPTER, 1),
            ME.tapped(THOPTER, 0),
            ME.pt(THOPTER, 3, 3),
            ME.colored(Zone::Battlefield, THOPTER, Colors::GREEN),
            ME.has_subtype(THOPTER, Subtype::Mutant, true),
            ME.has_subtype(THOPTER, Subtype::Thopter, false),
        ]),
    Scenario::new("The Master cannot target a milled creature card that was in a hand since")
        .interaction(&[NOTE, RAISE, STUDY])
        .battlefield(P0, &[MASTER, ISLAND, ISLAND, SWAMP])
        .hand(P0, &[NOTE, RAISE, STUDY])
        .library(P0, &[BEARS, SWAMP, ISLAND, MOUNTAIN, MOUNTAIN, ISLAND])
        .actions(&[
            ME.casts(NOTE),
            Resolve,
            ME.can_activate(MASTER, true),
            ME.casts(RAISE),
            Resolve,
            ME.casts(STUDY),
            Resolve,
            ME.picks(BEARS),
            ME.picks(MOUNTAIN),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.can_activate(MASTER, false),
        ]),
];

/// This module's scenarios by the card that has the ability.
pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[
    (RAUL, RAUL_SCENARIOS),
    (TATO, TATO_SCENARIOS),
    (MASTER, MASTER_SCENARIOS),
];
