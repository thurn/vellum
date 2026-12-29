//! Choosing and applying nonbasic land types: Planar Nexus's characteristic-defining ability
//! (CR 113.6a, CR 205.3i, CR 604.3) and March from Velis Vel's temporary copy and haste effect
//! (CR 608.2d, CR 613.1a, CR 613.1f).

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, ME, Resolve, THEM, advance_to};

use crate::names;

const MARCH: &str = names::MARCH_FROM_VELIS_VEL;
const NEXUS: &str = names::PLANAR_NEXUS;
const GATE: &str = names::SIMIC_GUILDGATE;
const CAVE: &str = names::URZAS_CAVE;
const WASTELAND: &str = names::WASTELAND;
const LIONS: &str = names::SAVANNAH_LIONS;
const BOLT: &str = names::LIGHTNING_BOLT;

pub const MARCH_FROM_VELIS_VEL: &[Scenario] = &[
    Scenario::new(
        "Chosen nonbasic land type copies model with haste; plain nonbasic land stays a land",
    )
    .interaction(&[NEXUS, GATE, WASTELAND])
    .battlefield(
        P0,
        &[
            LIONS,
            GATE,
            WASTELAND,
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
        ],
    )
    .hand(P0, &[NEXUS, MARCH])
    .actions(&[
        // Play Planar Nexus this turn so it would have summoning sickness without haste.
        ME.plays(NEXUS),
        ME.casts(MARCH),
        Resolve,
        ME.chooses_named("Gate"),
        // Simic Guildgate and Planar Nexus became copies of Savannah Lions (3 total);
        // Wasteland has no land subtypes and stays a land.
        ME.controls(LIONS, 3),
        ME.controls(WASTELAND, 1),
        ME.controls(GATE, 0),
        ME.controls(NEXUS, 0),
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(LIONS),
        ME.attacks_with(LIONS),
        ME.attacks_with(LIONS),
        advance_to(1, TurnStep::EndOfCombat),
        THEM.life(14),
        advance_to(2, TurnStep::PrecombatMain),
        // Copy and haste effects end at cleanup.
        ME.controls(LIONS, 1),
        ME.controls(GATE, 1),
        ME.controls(NEXUS, 1),
    ]),
    Scenario::new("Flashback chooses compound nonbasic land type Urza's and exiles the spell")
        .interaction(&[NEXUS, CAVE])
        .battlefield(
            P0,
            &[
                LIONS,
                CAVE,
                NEXUS,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .graveyard(P0, &[MARCH])
        .actions(&[
            Action::Cast {
                player: P0,
                card: MARCH,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            ME.chooses_named("Urza's"),
            ME.controls(LIONS, 3),
            ME.controls(CAVE, 0),
            ME.controls(NEXUS, 0),
            ME.has(Zone::Exile, MARCH, 1),
        ]),
    Scenario::new("Illegal target creature fizzles March from Velis Vel without choosing a type")
        .interaction(&[GATE, BOLT])
        .battlefield(
            P0,
            &[LIONS, GATE, names::ISLAND, names::ISLAND, names::ISLAND],
        )
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P0, &[MARCH])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(MARCH),
            THEM.casts(BOLT),
            THEM.targets(LIONS),
            Resolve,
            ME.has(Zone::Graveyard, LIONS, 1),
            ME.has(Zone::Graveyard, MARCH, 1),
            ME.controls(GATE, 1),
        ]),
];

pub const PLANAR_NEXUS: &[Scenario] =
    &[
        Scenario::new("Planar Nexus pays for a colored spell with its filter ability")
            .battlefield(P0, &[NEXUS, names::ISLAND])
            .hand(P0, &[LIONS])
            .actions(&[
                ME.casts(LIONS),
                Resolve,
                ME.controls(LIONS, 1),
                ME.tapped(NEXUS, 1),
                ME.tapped(names::ISLAND, 1),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(MARCH, MARCH_FROM_VELIS_VEL), (NEXUS, PLANAR_NEXUS)];
