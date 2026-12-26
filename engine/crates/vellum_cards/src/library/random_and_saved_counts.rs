//! Several cards taken at random at once, and a number of discarded cards that is kept while
//! later instructions draw ([CR 608.2h], [CR 701.9a]).
//!
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
//! [CR 701.9a]: https://yawgatog.com/resources/magic-rules/#R7019a

use vellum_card::CounterKind;
use vellum_engine::Zone;
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Resolve};

use crate::{names, props};

const REAP: &str = names::REAP_THE_PAST;
const PYROMANCER: &str = names::SEASONED_PYROMANCER;
const CULTIVATOR: &str = names::NANTUKO_CULTIVATOR;
const IMP: &str = names::STINKWEED_IMP;
const BEARS: &str = props::GREEN_CREATURE.card;
const SAMBAR: &str = props::VANILLA.card;
const BOLT: &str = props::INSTANT.card;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const ELEMENTAL: &str = "Elemental Token";

/// "Return X cards at random from your graveyard to your hand. Exile Reap the Past."
const REAPING: &[Scenario] = &[
    // Three picks of three cards return all of them, so no card is picked twice.
    Scenario::new("Reap the Past returns as many different cards as X")
        .hand(P0, &[REAP])
        .battlefield(P0, &[MOUNTAIN, FOREST, FOREST, FOREST, FOREST])
        .graveyard(P0, &[BEARS, SAMBAR, BOLT])
        .actions(&[
            ME.casts(REAP),
            ME.x(3),
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
            ME.has(Zone::Hand, SAMBAR, 1),
            ME.has(Zone::Hand, BOLT, 1),
            ME.has_cards(Zone::Graveyard, 0),
            ME.has(Zone::Exile, REAP, 1),
        ]),
    Scenario::new("Reap the Past returns a graveyard smaller than X")
        .hand(P0, &[REAP])
        .battlefield(P0, &[MOUNTAIN, FOREST, FOREST, FOREST, FOREST])
        .graveyard(P0, &[BEARS, BOLT])
        .actions(&[
            ME.casts(REAP),
            ME.x(3),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            ME.has_cards(Zone::Graveyard, 0),
            ME.has(Zone::Exile, REAP, 1),
        ]),
    Scenario::new("Reap the Past for zero returns nothing and is exiled")
        .hand(P0, &[REAP])
        .battlefield(P0, &[MOUNTAIN, FOREST])
        .graveyard(P0, &[BEARS])
        .actions(&[
            ME.casts(REAP),
            Resolve,
            ME.has_cards(Zone::Hand, 0),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Exile, REAP, 1),
        ]),
];

/// "Discard two cards, then draw two cards. For each nonland card discarded this way, create a
/// 1/1 red Elemental creature token."
const PYROMANCY: &[Scenario] = &[
    Scenario::new("Seasoned Pyromancer makes a token for the one nonland card discarded")
        .hand(P0, &[PYROMANCER, BEARS, PLAINS])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(PYROMANCER),
            Resolve,
            Resolve,
            ME.picks(BEARS),
            ME.has_cards(Zone::Hand, 2),
            ME.has(Zone::Hand, ISLAND, 2),
            ME.controls(ELEMENTAL, 1),
        ]),
    Scenario::new("Seasoned Pyromancer draws two and makes no token with an empty hand")
        .hand(P0, &[PYROMANCER])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(PYROMANCER),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            ME.controls(ELEMENTAL, 0),
        ]),
    // The first draw is replaced by dredge, after the discarded cards were counted.
    Scenario::new("Seasoned Pyromancer keeps its count across a dredged draw")
        .interaction(&[IMP])
        .hand(P0, &[PYROMANCER, BEARS, SAMBAR])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[IMP])
        .library(P0, &[ISLAND; 8])
        .actions(&[
            ME.casts(PYROMANCER),
            Resolve,
            Resolve,
            ME.picks(BEARS),
            ME.picks_up_to(IMP),
            ME.has(Zone::Hand, IMP, 1),
            ME.controls(ELEMENTAL, 2),
        ]),
];

/// "You may discard any number of land cards. Put that many +1/+1 counters on this creature and
/// draw that many cards."
const CULTIVATION: &[Scenario] = &[
    Scenario::new("Nantuko Cultivator discards two lands for two counters and two cards")
        .hand(P0, &[CULTIVATOR, PLAINS, MOUNTAIN, BEARS])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(CULTIVATOR),
            Resolve,
            Resolve,
            ME.picks_up_to(PLAINS),
            ME.picks_up_to(MOUNTAIN),
            ME.counters(CULTIVATOR, CounterKind::PlusOne, 2),
            ME.has(Zone::Hand, ISLAND, 2),
            ME.has(Zone::Hand, BEARS, 1),
        ]),
    Scenario::new("Nantuko Cultivator may discard no land")
        .hand(P0, &[CULTIVATOR, PLAINS])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(CULTIVATOR),
            Resolve,
            Resolve,
            ME.done_picking(),
            ME.counters(CULTIVATOR, CounterKind::PlusOne, 0),
            ME.has(Zone::Hand, PLAINS, 1),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Nantuko Cultivator counts the lands it discarded when a draw is dredged")
        .interaction(&[IMP])
        .hand(P0, &[CULTIVATOR, PLAINS, MOUNTAIN])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .graveyard(P0, &[IMP])
        .library(P0, &[ISLAND; 8])
        .actions(&[
            ME.casts(CULTIVATOR),
            Resolve,
            Resolve,
            ME.picks_up_to(PLAINS),
            ME.picks_up_to(MOUNTAIN),
            ME.picks_up_to(IMP),
            ME.counters(CULTIVATOR, CounterKind::PlusOne, 2),
            ME.has(Zone::Hand, IMP, 1),
            ME.has_cards(Zone::Hand, 2),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (REAP, REAPING),
    (PYROMANCER, PYROMANCY),
    (CULTIVATOR, CULTIVATION),
];
