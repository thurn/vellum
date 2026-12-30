//! Abilities that follow particular cards through a graveyard or exile: each card they move is a
//! new object there ([CR 400.7](https://yawgatog.com/resources/magic-rules/#R4007)).

use vellum_card::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, advance_to};

use crate::{names, props};

const WRAITH: &str = names::CANOPTEK_WRAITH;
const ARK: &str = names::GHOST_ARK;
const LUCIUS: &str = names::LUCIUS_THE_ETERNAL;
const TECHNOMANCER: &str = names::TECHNOMANCER;
const WAR: &str = names::THE_WAR_IN_HEAVEN;
const TRIUMPH: &str = names::TRIUMPH_OF_SAINT_KATHERINE;
const BOLT: &str = names::LIGHTNING_BOLT;
const TERROR: &str = names::TERROR;
const BEARS: &str = props::GREEN_CREATURE.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;

const SCOUTED: &[Scenario] =
    &[
        Scenario::new("The wraith is sacrificed for basic lands named as the chosen one")
            .battlefield(P0, &[WRAITH, ISLAND, ISLAND, ISLAND, SWAMP])
            .library(P0, &[ISLAND, SWAMP, ISLAND, ISLAND])
            .actions(&[
                ME.attacks_with(WRAITH),
                ME.picks_up_to(WRAITH),
                ME.picks(ISLAND),
                ME.picks_up_to(ISLAND),
                ME.picks_up_to(ISLAND),
                ME.has(Zone::Graveyard, WRAITH, 1),
                ME.controls(ISLAND, 5),
                ME.has(Zone::Library, SWAMP, 1),
            ]),
    ];

const BARGED: &[Scenario] =
    &[
        Scenario::new("Crewing gives artifact creature cards unearth, and only those")
            .battlefield(P0, &[ARK, BEARS, SWAMP, SWAMP, SWAMP])
            .graveyard(P0, &[THOPTER, BEARS])
            .library(P0, &[ISLAND, ISLAND])
            .library(P1, &[ISLAND, ISLAND])
            .actions(&[
                ME.can_activate(THOPTER, false),
                ME.activates(ARK, 1),
                ME.can_activate(BEARS, false),
                ME.activates_given(THOPTER, 0),
                Resolve,
                ME.controls(THOPTER, 1),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has(Zone::Exile, THOPTER, 1),
            ]),
    ];

const ARMORED: &[Scenario] = &[
    Scenario::new("Lucius returns when the chosen creature leaves the battlefield")
        .interaction(&[BOLT])
        .battlefield(P0, &[LUCIUS, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BOLT, BOLT])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(LUCIUS),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, LUCIUS, 1),
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.controls(LUCIUS, 1),
        ]),
    Scenario::new("Lucius stays in the graveyard when the creature leaves first")
        .interaction(&[BOLT])
        .battlefield(P0, &[LUCIUS, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BOLT, BOLT])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(LUCIUS),
            Resolve,
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, LUCIUS, 1),
            ME.has(Zone::Exile, LUCIUS, 0),
        ]),
];

const RAISED: &[Scenario] =
    &[
        Scenario::new("Technomancer returns an artifact creature card it did not mill")
            .battlefield(P0, &[SWAMP; 7])
            .hand(P0, &[TECHNOMANCER])
            .graveyard(P0, &[THOPTER, BEARS])
            .library(P0, &[ISLAND, ISLAND, ISLAND])
            .actions(&[
                ME.casts(TECHNOMANCER),
                Resolve,
                Resolve,
                ME.picks_up_to(THOPTER),
                ME.controls(THOPTER, 1),
                ME.has(Zone::Graveyard, BEARS, 1),
                ME.has(Zone::Graveyard, ISLAND, 3),
            ]),
    ];

const WARRED: &[Scenario] =
    &[
        Scenario::new("The third chapter returns creature cards with counters, as artifacts")
            .at(3, P0, TurnStep::Upkeep)
            .permanents(P0, &[Permanent::new(WAR).counters(CounterKind::Lore, 2)])
            .graveyard(P0, &[BEARS])
            .library(P0, &[ISLAND, ISLAND])
            .library(P1, &[ISLAND, ISLAND])
            .actions(&[
                ME.target_count(1),
                Resolve,
                ME.controls(BEARS, 1),
                ME.counters(BEARS, CounterKind::Necrodermis, 1),
            ]),
    ];

const PROTECTED: &[Scenario] = &[
    Scenario::new("The dead warrior and six cards go back on top of the library")
        .interaction(&[TERROR])
        .battlefield(P0, &[TRIUMPH, SWAMP, SWAMP])
        .hand(P0, &[TERROR])
        .library(P0, &[ISLAND; 7])
        .actions(&[
            ME.casts(TERROR),
            Resolve,
            Resolve,
            ME.has(Zone::Library, TRIUMPH, 1),
            ME.has(Zone::Library, ISLAND, 7),
            ME.has(Zone::Exile, TRIUMPH, 0),
        ]),
    Scenario::new("A library of five cards is shuffled whole with the dead warrior")
        .interaction(&[TERROR])
        .battlefield(P0, &[TRIUMPH, SWAMP, SWAMP])
        .hand(P0, &[TERROR])
        .library(P0, &[ISLAND; 5])
        .actions(&[
            ME.casts(TERROR),
            Resolve,
            Resolve,
            ME.has(Zone::Library, TRIUMPH, 1),
            ME.has(Zone::Library, ISLAND, 5),
            ME.has(Zone::Exile, TRIUMPH, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (WRAITH, SCOUTED),
    (ARK, BARGED),
    (LUCIUS, ARMORED),
    (TECHNOMANCER, RAISED),
    (WAR, WARRED),
    (TRIUMPH, PROTECTED),
];
