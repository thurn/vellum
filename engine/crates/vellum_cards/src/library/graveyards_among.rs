//! A permanent's permission to play a land and cast a spell in each of your turns from among the cards
//! that were put into graveyards from libraries this turn
//! ([`vellum_card::Ability::play_from_graveyards_each_turn_among`]) ([CR 601.3]): "A player can begin to
//! cast a spell only if a rule or effect allows that player to cast it".
//!
//! [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const CORAM: &str = names::CORAM_THE_UNDERTAKER;
/// Coram can't attack yet, so that no turn asks whether it does.
const ARRIVED: Permanent = Permanent::new(CORAM).sick();
const BOARD: &[Permanent] = &[
    ARRIVED,
    Permanent::new(ISLAND),
    Permanent::new(ISLAND),
    Permanent::new(SWAMP),
];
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
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;

/// Whether player 0 is offered a cast of the creature from a graveyard.
const fn castable(available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Graveyard,
        card: THOPTER,
        available,
    })
}

const fn with_coram(title: &'static str) -> Scenario {
    Scenario::new(title)
        .permanents(P0, BOARD)
        .library(P1, &[ISLAND; 4])
}

const FROM_LIBRARIES: &[Scenario] = &[
    with_coram("Coram plays a milled land and casts a milled spell in one turn")
        .interaction(&[NOTE])
        .hand(P0, &[NOTE])
        .library(P0, &[FOREST, THOPTER, ISLAND, ISLAND])
        .actions(&[
            ME.casts(NOTE),
            Resolve,
            ME.plays(FOREST),
            castable(true),
            ME.casts(THOPTER),
            Resolve,
            ME.controls(FOREST, 1),
            ME.controls(THOPTER, 1),
        ]),
    with_coram("Coram plays both from an opponent's graveyard, and its cards go back to them")
        .interaction(&[SCOUR])
        .hand(P0, &[SCOUR])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[FOREST, THOPTER, ISLAND, ISLAND])
        .actions(&[
            ME.casts(SCOUR),
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Graveyard, THOPTER, 1),
            ME.casts(THOPTER),
            Resolve,
            ME.plays(FOREST),
            ME.controls(THOPTER, 1),
            ME.controls(FOREST, 1),
            THEM.has_cards(Zone::Graveyard, 0),
        ]),
    with_coram("Coram casts one spell a turn, and the other milled card is too old on the next")
        .interaction(&[NOTE])
        .hand(P0, &[NOTE, ISLAND])
        .library(P0, &[THOPTER, THOPTER, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(NOTE),
            Resolve,
            ME.casts(THOPTER),
            Resolve,
            castable(false),
            advance_to(3, TurnStep::PrecombatMain),
            castable(false),
        ]),
    with_coram("A card that surveil put into the graveyard is one from a library")
        .interaction(&[CONSIDER])
        .hand(P0, &[CONSIDER])
        .library(P0, &[THOPTER, ISLAND, ISLAND])
        .actions(&[
            ME.casts(CONSIDER),
            Resolve,
            ME.picks_up_to(THOPTER),
            castable(true),
            ME.casts(THOPTER),
            Resolve,
            ME.controls(THOPTER, 1),
        ]),
    with_coram("A milled card that was in a hand since is a discarded one")
        .interaction(&[NOTE, RAISE, STUDY])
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
    Scenario::new("Coram reaches the graveyard of either of two opponents")
        .seats(3)
        .battlefield(P0, &[CORAM, ISLAND, ISLAND])
        .interaction(&[SCOUR])
        .hand(P0, &[SCOUR, SCOUR])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[FOREST, ISLAND, ISLAND])
        .library(P2, &[THOPTER, ISLAND, ISLAND])
        .actions(&[
            ME.casts(SCOUR),
            ME.targets_player(Player(P1)),
            Resolve,
            ME.casts(SCOUR),
            ME.targets_player(Player(P2)),
            Resolve,
            ME.plays(FOREST),
            ME.casts(THOPTER),
            Resolve,
            ME.controls(FOREST, 1),
            ME.controls(THOPTER, 1),
        ]),
];

/// This module's scenarios by the card that has the ability, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(CORAM, FROM_LIBRARIES)];
