//! Time counters that cards put on and take off suspended cards and permanents: vanishing 12 and
//! its "one or more counters are removed" trigger, a count of suspended cards, and suspend given
//! to an exiled card that lacks it.

use vellum_card_shared::props::Prop;
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Pick, Resolve, THEM, advance_to, stack};

use crate::names;

const REGENERATIONS: &str = names::REGENERATIONS_RESTORED;
const ECSTATIC: &str = names::ECSTATIC_BEAUTY;
const AMY: &str = names::AMY_POND;
const DOCTOR: &str = names::THE_ELEVENTH_DOCTOR;
const SOOTHSAYER: &str = names::SIBYLLINE_SOOTHSAYER;
const ROSE: &str = names::ROSE_TYLER;
const DINOSAURS: &str = names::DINOSAURS_ON_A_SPACESHIP;
const TRAVEL: &str = names::WIBBLY_WOBBLY_TIMEY_WIMEY;
/// A sorcery with "Suspend 1—{R}" that deals 3 damage. Its mana value is 3.
const RIFT_BOLT: &str = names::RIFT_BOLT;
const BEARER: &str = Prop::Vanilla;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const TIME: CounterKind = CounterKind::Time;

const VANISHING: &[Scenario] = &[Scenario::new(
    "Regenerations Restored scries and gains 1 life when a time counter leaves it",
)
.interaction(&[TRAVEL])
.permanents(
    P0,
    &[
        Permanent::new(ISLAND),
        Permanent::new(ISLAND),
        Permanent::new(REGENERATIONS).counters(TIME, 12),
    ],
)
.hand(P0, &[TRAVEL])
.library(P0, &[ISLAND])
.actions(&[
    ME.casts(TRAVEL),
    Resolve,
    ME.picks_up_to(REGENERATIONS),
    ME.answers(DecisionKind::YesNo, Pick::No),
    ME.counters(REGENERATIONS, TIME, 11),
    stack(1),
    Resolve,
    ME.life(21),
])];

const LAST_COUNTER: &[Scenario] =
    &[
        Scenario::new("Regenerations Restored exiles itself when its last counter goes")
            .interaction(&[TRAVEL])
            .permanents(
                P0,
                &[
                    Permanent::new(ISLAND),
                    Permanent::new(ISLAND),
                    Permanent::new(REGENERATIONS).counters(TIME, 1),
                ],
            )
            .hand(P0, &[TRAVEL])
            // Wibbly-wobbly draws the only card, so the scry that follows looks at nothing.
            .library(P0, &[ISLAND])
            .actions(&[
                ME.casts(TRAVEL),
                Resolve,
                ME.picks_up_to(REGENERATIONS),
                ME.answers(DecisionKind::YesNo, Pick::No),
                // Both triggers are this enchantment's. The sacrifice goes on the stack first, so the scry
                // resolves first.
                ME.answers(
                    DecisionKind::TriggerOrder,
                    Pick::Trigger {
                        card: REGENERATIONS,
                        ability: 2,
                    },
                ),
                stack(2),
                Resolve,
                ME.life(21),
                ME.has(Zone::Exile, REGENERATIONS, 1),
            ]),
    ];

const GIVEN_COUNTERS: &[Scenario] = &[Scenario::new(
    "Ecstatic Beauty puts four time counters only on the exiled card with suspend",
)
.interaction(&[RIFT_BOLT])
.battlefield(P0, &[MOUNTAIN; 3])
.hand(P0, &[ECSTATIC])
.library(
    P0,
    &[
        RIFT_BOLT, ISLAND, MOUNTAIN, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
    ],
)
.library(P1, &[ISLAND; 8])
.actions(&[
    ME.casts(ECSTATIC),
    Resolve,
    ME.has(Zone::Exile, RIFT_BOLT, 1),
    ME.has(Zone::Exile, ISLAND, 1),
    // One counter leaves in each of its owner's upkeeps, so the fourth is in turn 9.
    advance_to(9, TurnStep::Upkeep),
    Resolve,
    Resolve,
    ME.chooses(DecisionKind::CastOffer, RIFT_BOLT),
    ME.targets_player(THEM),
    Resolve,
    THEM.life(17),
])];

const TAKEN_BY_DAMAGE: &[Scenario] =
    &[
        Scenario::new(
            "Amy Pond takes that many time counters from a suspended card, which is cast",
        )
        .interaction(&[RIFT_BOLT])
        .battlefield(P0, &[AMY, MOUNTAIN])
        .hand(P0, &[RIFT_BOLT])
        .actions(&[
            ME.activates(RIFT_BOLT, 1),
            ME.attacks_with(AMY),
            ME.chooses(DecisionKind::CastOffer, RIFT_BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(15),
        ]),
    ];

const EXILED_FROM_HAND: &[Scenario] = &[Scenario::new(
    "The Eleventh Doctor suspends a card from hand with its mana value in time counters",
)
.battlefield(P0, &[DOCTOR])
.hand(P0, &[names::HILL_GIANT])
.library(P0, &[ISLAND; 8])
.library(P1, &[ISLAND; 8])
.actions(&[
    ME.attacks_with(DOCTOR),
    ME.picks_up_to(names::HILL_GIANT),
    ME.has(Zone::Exile, names::HILL_GIANT, 1),
    // Its mana value is 4, so the last counter leaves in its owner's fourth upkeep.
    advance_to(3, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.done_attacking(),
    advance_to(5, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.done_attacking(),
    advance_to(7, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.done_attacking(),
    ME.has(Zone::Exile, names::HILL_GIANT, 1),
    advance_to(9, TurnStep::Upkeep),
    Resolve,
    Resolve,
    ME.chooses(DecisionKind::CastOffer, names::HILL_GIANT),
    Resolve,
    ME.controls(names::HILL_GIANT, 1),
])];

const REVEALED: &[Scenario] = &[Scenario::new(
    "Sibylline Soothsayer exiles the first big enough card with three time counters",
)
.battlefield(P0, &[MOUNTAIN; 3])
.hand(P0, &[SOOTHSAYER])
.library(
    P0,
    &[
        ISLAND,
        names::HILL_GIANT,
        ISLAND,
        ISLAND,
        ISLAND,
        ISLAND,
        ISLAND,
    ],
)
.library(P1, &[ISLAND; 8])
.actions(&[
    ME.casts(SOOTHSAYER),
    Resolve,
    Resolve,
    ME.has(Zone::Exile, names::HILL_GIANT, 1),
    advance_to(3, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.done_attacking(),
    advance_to(5, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.done_attacking(),
    ME.has(Zone::Exile, names::HILL_GIANT, 1),
    advance_to(7, TurnStep::Upkeep),
    Resolve,
    Resolve,
    ME.chooses(DecisionKind::CastOffer, names::HILL_GIANT),
    Resolve,
    ME.controls(names::HILL_GIANT, 1),
])];

const COUNTED: &[Scenario] = &[Scenario::new(
    "Rose Tyler counts a suspended card and another permanent with a time counter",
)
.interaction(&[RIFT_BOLT])
.permanents(
    P0,
    &[
        Permanent::new(ROSE),
        Permanent::new(MOUNTAIN),
        Permanent::new(BEARER).counters(TIME, 3),
    ],
)
.hand(P0, &[RIFT_BOLT])
.actions(&[
    ME.activates(RIFT_BOLT, 1),
    ME.attacks_with(ROSE),
    ME.done_attacking(),
    Resolve,
    ME.counters(ROSE, TIME, 2),
])];

const REMOVED_IN_EXILE: &[Scenario] = &[Scenario::new(
    "Dinosaurs on a Spaceship makes a token when a time counter leaves it in exile",
)
.battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, PLAINS])
.hand(P0, &[DINOSAURS])
.library(P0, &[ISLAND; 3])
.library(P1, &[ISLAND; 3])
.actions(&[
    ME.activates(DINOSAURS, 1),
    ME.controls("Dinosaur Token", 0),
    advance_to(3, TurnStep::PrecombatMain),
    ME.controls("Dinosaur Token", 1),
])];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (REGENERATIONS, VANISHING),
    (REGENERATIONS, LAST_COUNTER),
    (ECSTATIC, GIVEN_COUNTERS),
    (AMY, TAKEN_BY_DAMAGE),
    (DOCTOR, EXILED_FROM_HAND),
    (SOOTHSAYER, REVEALED),
    (ROSE, COUNTED),
    (DINOSAURS, REMOVED_IN_EXILE),
];
