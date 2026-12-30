//! Instructions that act on what the instruction before them did: an amount read from the cards
//! a batch moved, a count of what was destroyed, and groups exiled and then returned or
//! replaced.

use vellum_card::{CounterKind, Zone};
use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const AMZU: &str = names::AMZU_SWARMS_HUNGER;
const PLUNDER: &str = names::MORBID_PLUNDER;
const BLOOD_MONEY: &str = names::BLOOD_MONEY;
const COURT: &str = names::DISORDER_IN_THE_COURT;
const ABSENCE: &str = names::UNEXPLAINED_ABSENCE;
const INTRUSION: &str = names::RUINOUS_INTRUSION;
const ALARM: &str = names::RAISE_THE_ALARM;
const INDESTRUCTIBLE: &str = names::DARKSTEEL_JUGGERNAUT;
const BEARS: &str = props::GREEN_CREATURE.card;
const FLIER: &str = props::FLIER.card;
const ELK: &str = props::VANILLA.card;
const ARTIFACT: &str = props::ARTIFACT.card;
const THIRD: Player = Player(P2);

/// Amzu's counters are the greatest mana value among the cards that left together, and taking
/// the offer is what it does once each turn.
pub const GREATEST_LEFT: &[Scenario] = &[Scenario::new(
    "Amzu reads the greatest mana value of the cards that leave together, once each turn",
)
.interaction(&[PLUNDER])
.battlefield(
    P0,
    &[
        AMZU,
        names::SWAMP,
        names::SWAMP,
        names::SWAMP,
        names::SWAMP,
        names::SWAMP,
        names::SWAMP,
    ],
)
.hand(P0, &[PLUNDER, PLUNDER])
.graveyard(P0, &[BEARS, FLIER, ELK])
.actions(&[
    ME.casts(PLUNDER),
    ME.target_count(2),
    ME.targets(BEARS),
    ME.targets(FLIER),
    Resolve,
    Resolve,
    ME.yes(),
    ME.controls("Insect Token", 1),
    ME.token_pt("Insect Token", 4, 4),
    ME.casts(PLUNDER),
    ME.target_count(1),
    Resolve,
    ME.controls("Insect Token", 1),
])];

/// A token and a creature that indestructible keeps earn no Treasure.
pub const DESTROYED: &[Scenario] =
    &[
        Scenario::new("Blood Money counts neither a token nor an indestructible creature")
            .interaction(&[INDESTRUCTIBLE, ALARM])
            .battlefield(
                P0,
                &[
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::PLAINS,
                    names::PLAINS,
                    BEARS,
                ],
            )
            .battlefield(P1, &[INDESTRUCTIBLE, ELK])
            .hand(P0, &[ALARM, BLOOD_MONEY])
            .actions(&[
                ME.casts(ALARM),
                Resolve,
                ME.controls("Soldier Token", 2),
                ME.casts(BLOOD_MONEY),
                Resolve,
                ME.controls("Treasure Token", 2),
                THEM.controls(INDESTRUCTIBLE, 1),
            ]),
    ];

/// The whole group exiled returns at the next end step, and X of 0 does nothing.
pub const RETURNED_TOGETHER: &[Scenario] = &[
    Scenario::new("Disorder in the Court returns every creature it exiled, tapped")
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                BEARS,
            ],
        )
        .battlefield(P1, &[ELK])
        .hand(P0, &[COURT])
        .actions(&[
            ME.casts(COURT),
            ME.x(2),
            ME.targets(BEARS),
            Resolve,
            ME.controls("Clue Token", 2),
            ME.controls(BEARS, 0),
            THEM.controls(ELK, 0),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.tapped(BEARS, 1),
            THEM.tapped(ELK, 1),
        ]),
    Scenario::new("Disorder in the Court with X of 0 exiles nothing and makes no Clue")
        .battlefield(P0, &[names::PLAINS, names::ISLAND, BEARS])
        .hand(P0, &[COURT])
        .actions(&[
            ME.casts(COURT),
            Resolve,
            ME.controls("Clue Token", 0),
            ME.controls(BEARS, 1),
        ]),
];

/// With three players, each player whose permanent was exiled cloaks one card.
pub const CLOAKED_BY_EACH: &[Scenario] =
    &[
        Scenario::new("Unexplained Absence has each player cloak for their own exiled permanent")
            .seats(3)
            .battlefield(
                P0,
                &[
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    ELK,
                ],
            )
            .battlefield(P1, &[FLIER])
            .battlefield(P2, &[BEARS])
            .hand(P0, &[ABSENCE])
            .library(P0, &[ARTIFACT, names::ISLAND])
            .library(P1, &[ARTIFACT, names::ISLAND])
            .library(P2, &[ARTIFACT, names::ISLAND])
            .actions(&[
                ME.casts(ABSENCE),
                ME.target_count(3),
                ME.targets(ELK),
                ME.targets(FLIER),
                Resolve,
                ME.has(Zone::Exile, ELK, 1),
                ME.face_down(ARTIFACT, 1),
                THEM.has(Zone::Exile, FLIER, 1),
                THEM.face_down(ARTIFACT, 1),
                THIRD.has(Zone::Exile, BEARS, 1),
                THIRD.face_down(ARTIFACT, 1),
            ]),
    ];

/// The mana value is that of the permanent as it was on the battlefield.
pub const MANA_VALUE_OF_THE_EXILED: &[Scenario] =
    &[
        Scenario::new("Ruinous Intrusion puts counters equal to the mana value of what it exiled")
            .battlefield(
                P0,
                &[
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    BEARS,
                ],
            )
            .battlefield(P1, &[ARTIFACT])
            .hand(P0, &[INTRUSION])
            .actions(&[
                ME.casts(INTRUSION),
                Resolve,
                ME.counters(BEARS, CounterKind::PlusOne, 1),
                THEM.has(Zone::Exile, ARTIFACT, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (AMZU, GREATEST_LEFT),
    (BLOOD_MONEY, DESTROYED),
    (COURT, RETURNED_TOGETHER),
    (ABSENCE, CLOAKED_BY_EACH),
    (INTRUSION, MANA_VALUE_OF_THE_EXILED),
];
