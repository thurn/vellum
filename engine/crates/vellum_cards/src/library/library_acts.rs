//! Act triggers on a player's library ([`vellum_engine::card::TriggerEvent::Acts`]):
//! "whenever you surveil" and "whenever an opponent searches their library". A surveil
//! triggers once it is done (see CR 701.25d), and a search of a player's own library triggers
//! once the spell or ability that searched has resolved (see CR 701.23f); a search of one's
//! own library is no opponent's. Also "you may mill" with too small a library.

use vellum_engine::TurnStep;
use vellum_engine::state::{CounterKind, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::names;

pub const SPYBUG: &str = names::DIMIR_SPYBUG;
pub const ARCHIVIST: &str = names::ARCHIVIST_OF_OGHMA;

const PROWLER: &str = names::LASYD_PROWLER;
const MAZE: &str = names::HEDGE_MAZE;
const DELTA: &str = names::POLLUTED_DELTA;
const DELVER: &str = names::DELVER_OF_SECRETS;

/// The last card leaves the library face up. Both players see its front in the graveyard.
const SURVEIL_LAST: &[Scenario] =
    &[
        Scenario::new("Hedge Maze surveils the last double-faced card into the graveyard")
            .interaction(&[DELVER])
            .hand(P0, &[MAZE])
            .library(P0, &[DELVER])
            .actions(&[
                ME.plays(MAZE),
                Resolve,
                ME.picks_up_to(DELVER),
                ME.has(Zone::Graveyard, DELVER, 1),
                ME.has_cards(Zone::Library, 0),
            ]),
    ];

/// Hedge Maze's enters ability surveils 1, and Dimir Spybug gets a counter once the surveil
/// is done, whether the card went to the graveyard or stayed on top.
pub const SURVEIL: &[Scenario] = &[
    Scenario::new("Hedge Maze's surveil puts a +1/+1 counter on Dimir Spybug")
        .interaction(&[MAZE])
        .battlefield(P0, &[SPYBUG])
        .hand(P0, &[MAZE])
        .library(P0, &[names::PLAINS, names::ISLAND])
        .actions(&[
            ME.plays(MAZE),
            Resolve,
            ME.picks_up_to(names::PLAINS),
            ME.has(Zone::Graveyard, names::PLAINS, 1),
            stack(1),
            Resolve,
            ME.counters(SPYBUG, CounterKind::PlusOne, 1),
            ME.pt(SPYBUG, 2, 2),
        ]),
    Scenario::new("Dimir Spybug gets a counter for a surveil that keeps the card on top")
        .interaction(&[MAZE])
        .battlefield(P0, &[SPYBUG])
        .hand(P0, &[MAZE])
        .library(P0, &[names::PLAINS, names::ISLAND])
        .actions(&[
            ME.plays(MAZE),
            Resolve,
            ME.done_picking(),
            ME.library_top(&[names::PLAINS]),
            Resolve,
            ME.counters(SPYBUG, CounterKind::PlusOne, 1),
        ]),
];

/// An opponent who cracks Polluted Delta searches their own library: Archivist of Oghma
/// triggers once the ability has resolved and the land is on the battlefield. Cracking your
/// own Polluted Delta is no opponent's search.
pub const SEARCH: &[Scenario] = &[
    Scenario::new(
        "An opponent's Polluted Delta gains Archivist of Oghma's controller 1 life and a card",
    )
    .interaction(&[DELTA])
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[ARCHIVIST])
    .permanents(P1, &[Permanent::new(DELTA)])
    .library(P1, &[names::ISLAND, names::PLAINS])
    .actions(&[
        THEM.activates(DELTA, 0),
        Resolve,
        THEM.picks_up_to(names::ISLAND),
        THEM.controls(names::ISLAND, 1),
        THEM.life(19),
        ME.life(20),
        stack(1),
        Resolve,
        ME.life(21),
        ME.has_cards(Zone::Hand, 1),
    ]),
    Scenario::new("Your own Polluted Delta doesn't trigger your Archivist of Oghma")
        .interaction(&[DELTA])
        .battlefield(P0, &[ARCHIVIST])
        .permanents(P0, &[Permanent::new(DELTA)])
        .library(P0, &[names::ISLAND, names::PLAINS])
        .actions(&[
            ME.activates(DELTA, 0),
            Resolve,
            ME.picks_up_to(names::ISLAND),
            ME.controls(names::ISLAND, 1),
            stack(0),
            ME.life(19),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

const PROWLER_CAST: Scenario = Scenario::setup()
    .battlefield(P0, &[names::FOREST; 4])
    .hand(P0, &[PROWLER]);

/// "You may mill cards equal to the number of lands you control" ([CR 701.17b]): "A player can't
/// mill a number of cards greater than the number of cards in their library. If given the choice
/// to do so, they can't choose to take that action."
///
/// [CR 701.17b]: https://yawgatog.com/resources/magic-rules/#R70117b
const MAY_MILL: &[Scenario] = &[
    PROWLER_CAST
        .titled("a player may mill exactly the cards their library holds")
        .library(P0, &[names::PLAINS; 4])
        .actions(&[
            ME.casts(PROWLER),
            Resolve,
            Resolve,
            ME.yes(),
            ME.has(Zone::Graveyard, names::PLAINS, 4),
        ]),
    PROWLER_CAST
        .titled("a player is not offered to mill more cards than their library holds")
        .library(P0, &[names::PLAINS; 3])
        .actions(&[
            ME.casts(PROWLER),
            Resolve,
            Resolve,
            stack(0),
            ME.has_cards(Zone::Graveyard, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (MAZE, SURVEIL_LAST),
    (SPYBUG, SURVEIL),
    (ARCHIVIST, SEARCH),
    (PROWLER, MAY_MILL),
];
