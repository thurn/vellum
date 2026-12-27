//! A permanent offers to reveal the first draw on each turn. The original card
//! remains in hand when its controller casts a copy (see CR 707.12).

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::{names, props::Prop};

const GOD: &str = names::GOD_ETERNAL_KEFNET;
const KERANOS: &str = names::KERANOS_GOD_OF_STORMS;
const DRAW: &str = names::DIVINATION;
const ISLAND: &str = names::ISLAND;
const STRIKE: &str = names::DEFIANT_STRIKE;

const FIRST: Scenario = Scenario::setup()
    .interaction(&[STRIKE, DRAW])
    .battlefield(P0, &[GOD, names::PLAINS, ISLAND])
    .hand(P0, &[STRIKE])
    .library(P0, &[DRAW, names::FOREST, names::MOUNTAIN]);

const SCENARIOS: &[Scenario] = &[
    FIRST
        .at(2, P1, TurnStep::PrecombatMain)
        .titled("A sorcery drawn on the opponent's turn costs only one blue mana to copy and cast")
        .actions(&[
            ME.casts(STRIKE),
            Resolve,
            ME.yes(),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, DRAW),
            Resolve,
            ME.has(Zone::Hand, DRAW, 1),
            ME.has(Zone::Graveyard, DRAW, 0),
            ME.has(Zone::Hand, names::FOREST, 1),
            ME.has(Zone::Hand, names::MOUNTAIN, 1),
            ME.tapped(ISLAND, 1),
        ]),
    FIRST
        .titled("Declining the reveal keeps the original sorcery without a trigger")
        .actions(&[
            ME.casts(STRIKE),
            Resolve,
            ME.no(),
            stack(0),
            ME.has(Zone::Hand, DRAW, 1),
        ]),
    Scenario::new("Revealing a land does not offer the sorcery drawn immediately after it")
        .interaction(&[DRAW])
        .battlefield(P0, &[GOD, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[DRAW])
        .library(P0, &[names::FOREST, DRAW])
        .actions(&[
            ME.casts(DRAW),
            Resolve,
            ME.yes(),
            stack(0),
            ME.has(Zone::Hand, DRAW, 1),
            ME.has(Zone::Hand, names::FOREST, 1),
        ]),
    Scenario::new("The revealed sorcery can be copied after it is discarded")
        .interaction(&[names::FAITHLESS_LOOTING, DRAW])
        .battlefield(P0, &[GOD, names::MOUNTAIN, ISLAND])
        .hand(P0, &[names::FAITHLESS_LOOTING, names::PLAINS, names::SWAMP])
        .library(P0, &[DRAW, names::FOREST, ISLAND, ISLAND])
        .actions(&[
            ME.casts(names::FAITHLESS_LOOTING),
            Resolve,
            ME.yes(),
            ME.picks(DRAW),
            ME.picks(names::PLAINS),
            ME.has(Zone::Graveyard, DRAW, 1),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, DRAW),
            Resolve,
            ME.has(Zone::Graveyard, DRAW, 1),
            ME.has(Zone::Hand, ISLAND, 2),
        ]),
    Scenario::new("The God can return from exile third from the top")
        .interaction(&[names::SWORDS_TO_PLOWSHARES])
        .battlefield(P0, &[GOD, names::PLAINS])
        .hand(P0, &[names::SWORDS_TO_PLOWSHARES])
        .library(P0, &[ISLAND, names::FOREST, names::MOUNTAIN])
        .actions(&[
            ME.casts(names::SWORDS_TO_PLOWSHARES),
            Resolve,
            Resolve,
            ME.yes(),
            ME.library_top(&[ISLAND, names::FOREST, GOD, names::MOUNTAIN]),
        ]),
    Scenario::new("The God can return from the graveyard third from the top")
        .interaction(&[names::MURDER])
        .battlefield(P0, &[GOD, names::SWAMP, names::SWAMP, names::SWAMP])
        .hand(P0, &[names::MURDER])
        .library(P0, &[ISLAND, names::FOREST, names::MOUNTAIN])
        .actions(&[
            ME.casts(names::MURDER),
            Resolve,
            Resolve,
            ME.yes(),
            ME.library_top(&[ISLAND, names::FOREST, GOD, names::MOUNTAIN]),
        ]),
];

const KERANOS_SCENARIOS: &[Scenario] = &[
    Scenario::new(
        "Revealing a land as the first draw on your turn draws one card without recursion",
    )
    .interaction(&[DRAW])
    .battlefield(P0, &[KERANOS, ISLAND, ISLAND, ISLAND])
    .hand(P0, &[DRAW])
    .library(P0, &[names::FOREST, names::MOUNTAIN, names::PLAINS])
    .actions(&[
        ME.casts(DRAW),
        Resolve,
        Resolve,
        stack(0),
        ME.has(Zone::Hand, names::FOREST, 1),
        ME.has(Zone::Hand, names::MOUNTAIN, 1),
        ME.has(Zone::Hand, names::PLAINS, 1),
    ]),
    Scenario::new(
        "Revealing a nonland as the first draw on your turn deals 3 damage to any target",
    )
    .interaction(&[DRAW])
    .battlefield(P0, &[KERANOS, ISLAND, ISLAND, ISLAND])
    .hand(P0, &[DRAW])
    .library(P0, &[DRAW, names::FOREST])
    .actions(&[
        ME.casts(DRAW),
        Resolve,
        ME.targets_player(THEM),
        Resolve,
        stack(0),
        THEM.life(17),
        ME.has(Zone::Hand, DRAW, 1),
        ME.has(Zone::Hand, names::FOREST, 1),
    ]),
    Scenario::new("Drawing first on an opponent's turn does not trigger the storm god")
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[STRIKE, DRAW])
        .battlefield(P0, &[KERANOS, names::PLAINS, Prop::GreenCreature])
        .battlefield(P1, &[names::PLAINS])
        .hand(P0, &[STRIKE])
        .hand(P1, &[STRIKE])
        .library(P0, &[DRAW])
        .actions(&[
            THEM.passes(),
            ME.casts(STRIKE),
            Resolve,
            stack(0),
            ME.has(Zone::Hand, DRAW, 1),
            THEM.life(20),
        ]),
];

pub(super) static BY_CARD: &[(&str, &[Scenario])] =
    &[(GOD, SCENARIOS), (KERANOS, KERANOS_SCENARIOS)];
