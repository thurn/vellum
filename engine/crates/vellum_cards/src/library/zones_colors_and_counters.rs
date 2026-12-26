//! A target in any of three zones ([CR 115.1](https://yawgatog.com/resources/magic-rules/#R1151)),
//! one target for each color, a sacrifice by the controller of what granted an ability, a card
//! played from the top of a library under a mana value limit and a card put onto the
//! battlefield with a counter.

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const DETOUR: &str = names::ENDLESS_DETOUR;
const GALLERY: &str = names::ROGUES_GALLERY;
const RANSOM: &str = names::HOLD_FOR_RANSOM;
const ENVOY: &str = names::ZIATORAS_ENVOY;
const ELSPETH: &str = names::ELSPETH_RESPLENDENT;
const DISENCHANT: &str = names::DISENCHANT;
const WATCHWOLF: &str = names::WATCHWOLF;
const BEARS: &str = names::GRIZZLY_BEARS;

const DETOUR_LANDS: &[&str] = &[names::FOREST, names::PLAINS, names::ISLAND];

const DETOURS: &[Scenario] = &[
    Scenario::new("Endless Detour puts a card in a graveyard on top of its owner's library")
        .battlefield(P0, DETOUR_LANDS)
        // The Plains keeps P0's main phase a decision once the stack is empty.
        .hand(P0, &[DETOUR, names::PLAINS])
        .graveyard(P1, &[BEARS])
        .library(P1, &[names::ISLAND])
        .actions(&[
            ME.casts(DETOUR),
            Resolve,
            THEM.yes(),
            THEM.library_top(&[BEARS, names::ISLAND]),
        ]),
    Scenario::new("Endless Detour moves a spell to the bottom of its owner's library")
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::PLAINS,
                names::ISLAND,
                names::FOREST,
                names::FOREST,
            ],
        )
        .hand(P0, &[DETOUR, BEARS])
        .library(P0, &[names::ISLAND])
        .actions(&[
            ME.casts(BEARS),
            ME.casts(DETOUR),
            Resolve,
            ME.no(),
            ME.library_top(&[names::ISLAND, BEARS]),
            ME.controls(BEARS, 0),
        ]),
];

const GALLERIES: &[Scenario] = &[Scenario::new(
    "Rogues' Gallery returns a two-color creature card for only one of its colors",
)
.battlefield(P0, &[names::SWAMP, names::SWAMP, names::SWAMP])
.hand(P0, &[GALLERY])
.graveyard(P0, &[WATCHWOLF, BEARS])
.actions(&[
    ME.casts(GALLERY),
    // One creature card for white, and then the other for green.
    ME.target_count(1),
    ME.target_count(1),
    Resolve,
    ME.has(Zone::Hand, WATCHWOLF, 1),
    ME.has(Zone::Hand, BEARS, 1),
])];

const SEVEN_PLAINS_AND_BEARS: &[&str] = &[
    names::PLAINS,
    names::PLAINS,
    names::PLAINS,
    names::PLAINS,
    names::PLAINS,
    names::PLAINS,
    names::PLAINS,
    BEARS,
];

const NINE_PLAINS_AND_BEARS: &[&str] = &[
    names::PLAINS,
    names::PLAINS,
    names::PLAINS,
    names::PLAINS,
    names::PLAINS,
    names::PLAINS,
    names::PLAINS,
    names::PLAINS,
    names::PLAINS,
    BEARS,
];

const RANSOMS: &[Scenario] = &[
    Scenario::new("Hold for Ransom's controller sacrifices it and draws, not the activator")
        .battlefield(P0, &[names::PLAINS, names::PLAINS])
        .hand(P0, &[RANSOM])
        .library(P0, &[names::ISLAND])
        .battlefield(P1, SEVEN_PLAINS_AND_BEARS)
        .library(P1, &[names::FOREST])
        .actions(&[
            ME.casts(RANSOM),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.activates_granted(BEARS, 0),
            Resolve,
            ME.has(Zone::Graveyard, RANSOM, 1),
            ME.has(Zone::Hand, names::ISLAND, 1),
            THEM.controls(BEARS, 1),
        ]),
    Scenario::new("Hold for Ransom destroyed in response: its controller still draws")
        .interaction(&[DISENCHANT])
        .battlefield(P0, &[names::PLAINS, names::PLAINS])
        .hand(P0, &[RANSOM])
        .library(P0, &[names::ISLAND])
        .battlefield(P1, NINE_PLAINS_AND_BEARS)
        .hand(P1, &[DISENCHANT])
        .library(P1, &[names::FOREST])
        .actions(&[
            ME.casts(RANSOM),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.activates_granted(BEARS, 0),
            THEM.casts(DISENCHANT),
            Resolve,
            ME.has(Zone::Graveyard, RANSOM, 1),
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 1),
        ]),
];

const ENVOYS: &[Scenario] = &[
    Scenario::new("Ziatora's Envoy may play a land despite the mana value limit")
        .battlefield(P0, &[ENVOY])
        .library(P0, &[names::FOREST])
        .library(P1, &[names::ISLAND])
        .actions(&[
            ME.attacks_with(ENVOY),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, names::FOREST),
            ME.controls(names::FOREST, 1),
        ]),
    Scenario::new("Ziatora's Envoy casts a spell no greater than the damage for free")
        .battlefield(P0, &[ENVOY])
        .library(P0, &[BEARS])
        .library(P1, &[names::ISLAND])
        .actions(&[
            ME.attacks_with(ENVOY),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BEARS),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
];

const ELSPETHS: &[Scenario] =
    &[
        Scenario::new("Elspeth Resplendent's card enters with a shield counter")
            .battlefield(P0, &[ELSPETH])
            .library(P0, &[BEARS, names::ISLAND])
            .actions(&[
                ME.activates(ELSPETH, 1),
                Resolve,
                ME.yes(),
                ME.picks(BEARS),
                ME.controls(BEARS, 1),
                ME.counters(BEARS, CounterKind::Shield, 1),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DETOUR, DETOURS),
    (GALLERY, GALLERIES),
    (RANSOM, RANSOMS),
    (ENVOY, ENVOYS),
    (ELSPETH, ELSPETHS),
];
