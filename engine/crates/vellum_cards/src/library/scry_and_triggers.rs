//! Scry and excess-damage carried counts, per-token creation triggers, and final Saga chapter
//! resolution triggers:
//!
//! - Carrying the number of cards looked at on `Act::Scry` (CR 701.22a): `Celeborn the Wise`
//!   and `Elvish Mariner`.
//! - Carrying excess noncombat damage on `TriggerEvent::DealtExcessNoncombatDamage` (CR 120.4a):
//!   `Fall of Cair Andros`.
//! - Per-token creation triggers (`TriggerEvent::CreatesTokenEach`, CR 603.2c):
//!   `Rosie Cotton of South Lane` and `Mirkwood Bats`.
//! - Final Saga chapter resolution triggers (`TriggerEvent::FinalSagaChapterResolves`, CR 715.2d):
//!   `Tom Bombadil`.

use vellum_engine::TurnStep;
use vellum_engine::state::{CounterKind, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

const CELEBORN: &str = names::CELEBORN_THE_WISE;
const MARINER: &str = names::ELVISH_MARINER;
const CAIR_ANDROS: &str = names::FALL_OF_CAIR_ANDROS;
const ROSIE: &str = names::ROSIE_COTTON_OF_SOUTH_LANE;
const BATS: &str = names::MIRKWOOD_BATS;
const TOM: &str = names::TOM_BOMBADIL;

/// Scrying carries the number of cards actually looked at (CR 701.22a): Preordain scrying 2
/// pumps Celeborn the Wise by +2/+2 and lets Elvish Mariner tap two nonland permanents.
pub const SCRY_CARRIED: &[Scenario] = &[
    Scenario::new("Celeborn the Wise gets +2/+2 until end of turn when Preordain scries 2")
        .interaction(&[names::PREORDAIN])
        .battlefield(P0, &[CELEBORN, names::ISLAND])
        .hand(P0, &[names::PREORDAIN])
        .library(P0, &[names::PLAINS, names::FOREST, names::MOUNTAIN])
        .actions(&[
            ME.casts(names::PREORDAIN),
            Resolve,
            // Put none on bottom; keep both on top in order.
            ME.done_picking(),
            ME.picks(names::PLAINS),
            // Celeborn's scry trigger is on the stack carrying 2.
            stack(1),
            Resolve,
            ME.pt(CELEBORN, 5, 5),
        ]),
    Scenario::new("Celeborn the Wise counts only cards actually looked at in a 1-card library")
        .interaction(&[names::PREORDAIN])
        .battlefield(P0, &[CELEBORN, names::ISLAND])
        .hand(P0, &[names::PREORDAIN])
        .library(P0, &[names::PLAINS])
        .actions(&[
            ME.casts(names::PREORDAIN),
            Resolve,
            ME.done_picking(),
            stack(1),
            Resolve,
            ME.pt(CELEBORN, 4, 4),
        ]),
];

pub const MARINER_SCRY: &[Scenario] =
    &[
        Scenario::new("Elvish Mariner taps up to two nonland permanents when Preordain scries 2")
            .interaction(&[names::PREORDAIN, names::LLANOWAR_ELVES])
            .battlefield(P0, &[MARINER, names::ISLAND])
            .battlefield(P1, &[names::GRIZZLY_BEARS, names::LLANOWAR_ELVES])
            .hand(P0, &[names::PREORDAIN])
            .library(P0, &[names::PLAINS, names::FOREST, names::MOUNTAIN])
            .actions(&[
                ME.casts(names::PREORDAIN),
                Resolve,
                ME.done_picking(),
                ME.picks(names::PLAINS),
                ME.target_count(2),
                ME.targets(names::GRIZZLY_BEARS),
                ME.targets(names::LLANOWAR_ELVES),
                Resolve,
                THEM.tapped(names::GRIZZLY_BEARS, 1),
                THEM.tapped(names::LLANOWAR_ELVES, 1),
            ]),
    ];

/// Excess noncombat damage carries the excess amount (CR 120.4a): Lightning Bolt dealing 3 to
/// a 1/1 deals 2 excess damage, so Fall of Cair Andros amasses Orcs 2.
pub const EXCESS_CARRIED: &[Scenario] = &[
    Scenario::new("Fall of Cair Andros amasses Orcs 2 from 2 excess noncombat damage")
        .interaction(&[names::LIGHTNING_BOLT, names::LLANOWAR_ELVES])
        .battlefield(P0, &[CAIR_ANDROS, names::MOUNTAIN])
        .battlefield(P1, &[names::LLANOWAR_ELVES])
        .hand(P0, &[names::LIGHTNING_BOLT])
        .actions(&[
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets(names::LLANOWAR_ELVES),
            Resolve,
            stack(1),
            Resolve,
            ME.has(Zone::Battlefield, "Orc Army Token", 1),
            ME.token_pt("Orc Army Token", 2, 2),
        ]),
    // See CR 120.10: what "those sources together dealt" is compared with lethal damage, so
    // two creatures that each deal more than lethal damage at once trigger it once.
    Scenario::new("two creatures that deal excess damage at once make one Army of the total")
        .interaction(&[
            names::ALLIES_AT_LAST,
            names::CRAW_WURM,
            names::BALDUVIAN_BEARS,
        ])
        .battlefield(
            P0,
            &[
                CAIR_ANDROS,
                names::CRAW_WURM,
                names::CRAW_WURM,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .battlefield(P1, &[names::BALDUVIAN_BEARS])
        .hand(P0, &[names::ALLIES_AT_LAST])
        .actions(&[
            ME.casts(names::ALLIES_AT_LAST),
            ME.target_count(2),
            Resolve,
            stack(1),
            Resolve,
            ME.token_pt("Orc Army Token", 10, 10),
        ]),
];

/// Creating two tokens simultaneously triggers per-token abilities twice (CR 603.2c).
pub const TOKEN_EACH_ROSIE: &[Scenario] =
    &[
        Scenario::new("Rosie Cotton triggers twice when Raise the Alarm creates two tokens")
            .interaction(&[names::RAISE_THE_ALARM])
            .battlefield(
                P0,
                &[ROSIE, names::GRIZZLY_BEARS, names::PLAINS, names::PLAINS],
            )
            .hand(P0, &[names::RAISE_THE_ALARM])
            .actions(&[
                ME.casts(names::RAISE_THE_ALARM),
                Resolve,
                ME.targets(names::GRIZZLY_BEARS),
                ME.targets(names::GRIZZLY_BEARS),
                Resolve,
                Resolve,
                ME.counters(names::GRIZZLY_BEARS, CounterKind::PlusOne, 2),
                ME.pt(names::GRIZZLY_BEARS, 4, 4),
            ]),
    ];

pub const TOKEN_EACH_BATS: &[Scenario] =
    &[
        Scenario::new("Mirkwood Bats triggers twice when Raise the Alarm creates two tokens")
            .interaction(&[names::RAISE_THE_ALARM])
            .battlefield(P0, &[BATS, names::PLAINS, names::PLAINS])
            .hand(P0, &[names::RAISE_THE_ALARM])
            .actions(&[
                ME.casts(names::RAISE_THE_ALARM),
                Resolve,
                stack(2),
                Resolve,
                Resolve,
                THEM.life(18),
            ]),
    ];

/// Tom Bombadil triggers when a Saga's final chapter ability finishes resolving (CR 715.2d).
pub const FINAL_SAGA_CHAPTER: &[Scenario] = &[Scenario::new(
    "Tom Bombadil puts the next Saga from library onto the battlefield on final chapter",
)
.interaction(&[names::ERA_OF_ENLIGHTENMENT, names::URZAS_SAGA])
.at(1, P1, TurnStep::End)
.battlefield(P0, &[TOM])
.permanents(
    P0,
    &[Permanent::new(names::ERA_OF_ENLIGHTENMENT).counters(CounterKind::Lore, 2)],
)
.library(
    P0,
    &[
        names::ISLAND,
        names::PLAINS,
        names::FOREST,
        names::URZAS_SAGA,
    ],
)
.library(P1, &[names::ISLAND; 2])
.actions(&[
    advance_to(2, TurnStep::PrecombatMain),
    // PrecombatMain begins: Era of Enlightenment gets its 3rd lore counter; chapter III
    // triggers and resolves, exiling and returning it transformed, then Tom Bombadil
    // triggers.
    Resolve,
    stack(1),
    Resolve,
    ME.has(Zone::Battlefield, names::URZAS_SAGA, 1),
])];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (CELEBORN, SCRY_CARRIED),
    (MARINER, MARINER_SCRY),
    (CAIR_ANDROS, EXCESS_CARRIED),
    (ROSIE, TOKEN_EACH_ROSIE),
    (BATS, TOKEN_EACH_BATS),
    (TOM, FINAL_SAGA_CHAPTER),
];
