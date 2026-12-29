//! Copy exceptions that halve last-known power and toughness (`CopyChange::HalfLastPowerToughnessUp`,
//! CR 707.2, CR 608.2h) and copy exceptions that retain a static legend-rule exemption per
//! controller (CR 707.9a, CR 704.5j).

use vellum_card::{CounterKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const SAKASHIMA: &str = names::SAKASHIMA_OF_A_THOUSAND_FACES;
const SAW_IN_HALF: &str = names::SAW_IN_HALF;
const BEARS: &str = names::GRIZZLY_BEARS;
const VANILLA: &str = props::VANILLA.card;
const GIANT: &str = names::HILL_GIANT;
const LEGEND: &str = names::ISAMARU_HOUND_OF_KONDA;
const CHIEFTAIN: &str = names::STONEHOOF_CHIEFTAIN;
const CLONE: &str = names::CLONE;
const DRESS_DOWN: &str = names::DRESS_DOWN;
const MURDER: &str = names::MURDER;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const PLUS: CounterKind = CounterKind::PlusOne;

const SAW_IN_HALF_SCENARIOS: &[Scenario] = &[
    Scenario::new(
        "Saw in Half halves odd power and toughness modified by counters, rounded up separately",
    )
    .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
    // 2/1 with three +1/+1 counters is 5/4; halved and rounded up separately gives 3/2.
    .permanents(P0, &[Permanent::new(VANILLA).counters(PLUS, 3)])
    .hand(P0, &[SAW_IN_HALF])
    .actions(&[
        ME.casts(SAW_IN_HALF),
        ME.has(Zone::Graveyard, VANILLA, 1),
        ME.controls(VANILLA, 2),
        ME.token_pt(VANILLA, 3, 2),
        ME.counters(VANILLA, PLUS, 0),
    ]),
    Scenario::new("Saw in Half creates no tokens when targeting an indestructible creature")
        .interaction(&[CHIEFTAIN])
        .battlefield(P0, &[CHIEFTAIN, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[SAW_IN_HALF])
        .actions(&[
            ME.casts(SAW_IN_HALF),
            ME.controls(CHIEFTAIN, 1),
            ME.has(Zone::Graveyard, CHIEFTAIN, 0),
        ]),
    Scenario::new("Copying a Saw in Half token keeps the halved base power and toughness")
        .interaction(&[CLONE])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, ISLAND, ISLAND, ISLAND, ISLAND])
        // 2/2 with three +1/+1 counters is 5/5; halved and rounded up gives 3/3.
        .permanents(P0, &[Permanent::new(BEARS).counters(PLUS, 3)])
        .hand(P0, &[SAW_IN_HALF, CLONE])
        .actions(&[
            ME.casts(SAW_IN_HALF),
            ME.controls(BEARS, 2),
            ME.token_pt(BEARS, 3, 3),
            ME.casts(CLONE),
            ME.picks_up_to(BEARS),
            ME.controls(BEARS, 3),
            ME.pt(BEARS, 3, 3),
        ]),
    Scenario::new("Saw in Half creates tokens for the destroyed creature's last controller")
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .permanents(P1, &[Permanent::new(BEARS).counters(PLUS, 3)])
        .hand(P0, &[SAW_IN_HALF])
        .actions(&[
            ME.casts(SAW_IN_HALF),
            ME.controls(BEARS, 0),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.controls(BEARS, 2),
            THEM.token_pt(BEARS, 3, 3),
        ]),
];

const SAKASHIMA_SCENARIOS: &[Scenario] = &[
    Scenario::new(
        "Sakashima keeps its legend rule exception as a copy while opponents still obey the legend rule",
    )
    .interaction(&[LEGEND])
    .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
    .permanents(P0, &[Permanent::new(LEGEND).tapped()])
    .hand(P0, &[SAKASHIMA])
    .battlefield(P1, &[LEGEND, PLAINS])
    .hand(P1, &[LEGEND])
    .library(P0, &[ISLAND, ISLAND])
    .library(P1, &[PLAINS, PLAINS])
    .actions(&[
        ME.casts(SAKASHIMA),
        Resolve,
        ME.picks_up_to(LEGEND),
        ME.controls(LEGEND, 2),
        advance_to(2, TurnStep::PrecombatMain),
        THEM.casts(LEGEND),
        Resolve,
        THEM.picks(LEGEND),
        THEM.controls(LEGEND, 1),
        THEM.has(Zone::Graveyard, LEGEND, 1),
        ME.controls(LEGEND, 2),
    ]),
    Scenario::new("Copying Sakashima copies its legend rule exception")
        .interaction(&[GIANT, CLONE, MURDER, LEGEND])
        .battlefield(
            P0,
            &[
                GIANT, LEGEND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
                PLAINS,
            ],
        )
        .hand(P0, &[SAKASHIMA, CLONE, LEGEND])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P1, &[MURDER, MURDER])
        .actions(&[
            ME.casts(SAKASHIMA),
            Resolve,
            ME.picks_up_to(GIANT),
            ME.controls(GIANT, 2),
            // Remove the original Hill Giant so Clone unambiguously copies Sakashima.
            ME.passes(),
            THEM.casts(MURDER),
            THEM.targets(GIANT),
            Resolve,
            ME.controls(GIANT, 1),
            ME.casts(CLONE),
            Resolve,
            ME.picks_up_to(GIANT),
            ME.controls(GIANT, 2),
            // Cast a second Isamaru, then remove Sakashima; Clone keeps both Isamarus alive.
            ME.casts(LEGEND),
            Resolve,
            ME.controls(LEGEND, 2),
            ME.passes(),
            THEM.casts(MURDER),
            THEM.targets(GIANT),
            ME.controls(LEGEND, 2),
        ]),
    Scenario::new("Losing Sakashima's exception while two legends remain enforces the legend rule")
        .interaction(&[LEGEND, DRESS_DOWN])
        .battlefield(P0, &[LEGEND, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[SAKASHIMA])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[DRESS_DOWN])
        .actions(&[
            ME.casts(SAKASHIMA),
            Resolve,
            ME.picks_up_to(LEGEND),
            ME.controls(LEGEND, 2),
            THEM.casts(DRESS_DOWN),
            ME.picks(LEGEND),
            ME.controls(LEGEND, 1),
            ME.has(Zone::Graveyard, SAKASHIMA, 1),
        ]),
];

pub const BY_CARD: &[(&str, &[Scenario])] = &[
    (SAW_IN_HALF, SAW_IN_HALF_SCENARIOS),
    (SAKASHIMA, SAKASHIMA_SCENARIOS),
];
