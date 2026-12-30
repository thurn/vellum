//! Loyalty abilities that are copied as they are activated ([CR 707.10]), moved onto
//! planeswalkers as they enter, and activated at instant speed ([CR 606.3]).
//!
//! [CR 606.3]: https://yawgatog.com/resources/magic-rules/#R6063
//! [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

const ARCHAIC: &str = names::ABSTRUSE_ARCHAIC;
const BEACON: &str = names::GATEWATCH_BEACON;
const PHOENIX: &str = names::JAYAS_PHOENIX;
const LEORI: &str = names::LEORI_SPARKTOUCHED_HUNTER;
const TEFERI: &str = names::TEFERI_TEMPORAL_ARCHMAGE;
/// Its \u{2212}2: 2 damage to any target.
const CHANDRA: &str = names::CHANDRA_NOVICE_PYROMANCER;
/// Its +2: each player draws a card.
const JACE: &str = names::JACE_BELEREN;
/// {3}, {T}: 1 damage to any target. Colorless.
const ROD: &str = names::ROD_OF_RUIN;
/// {T}: 1 damage to any target. Blue.
const TIM: &str = names::PRODIGAL_SORCERER;
const ISLAND: &str = names::ISLAND;

const LEORI_SCENARIOS: &[Scenario] = &[Scenario::new(
    "Leori copies the abilities of planeswalkers of the chosen type and of no other",
)
.interaction(&[CHANDRA, JACE, ROD])
.battlefield(P0, &[LEORI, CHANDRA, JACE, ROD, ISLAND, ISLAND, ISLAND])
.library(P0, &[ISLAND, ISLAND, ISLAND])
.actions(&[
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(LEORI),
    advance_to(1, TurnStep::CombatDamage),
    Resolve,
    ME.chooses_named("Chandra"),
    advance_to(1, TurnStep::PostcombatMain),
    ME.activates(CHANDRA, 2),
    ME.targets_player(THEM),
    stack(2),
    Resolve,
    ME.targets_player(THEM),
    Resolve,
    Resolve,
    THEM.life(13),
    ME.activates(JACE, 0),
    stack(1),
])];

const PHOENIX_SCENARIOS: &[Scenario] = &[
    Scenario::new("two Jaya's Phoenixes each copy the next loyalty ability, and only that one")
        .interaction(&[CHANDRA, JACE, ROD])
        .battlefield(
            P0,
            &[PHOENIX, PHOENIX, CHANDRA, JACE, ROD, ISLAND, ISLAND, ISLAND],
        )
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(PHOENIX),
            ME.attacks_with(PHOENIX),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            ME.activates(CHANDRA, 2),
            ME.targets_player(THEM),
            stack(3),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(8),
            ME.activates(JACE, 0),
            stack(1),
        ]),
    Scenario::new("Jaya's Phoenix copies the ability of a planeswalker that its cost removed")
        .interaction(&[CHANDRA])
        .battlefield(P0, &[PHOENIX])
        .permanents(
            P0,
            &[Permanent::new(CHANDRA).counters(CounterKind::Loyalty, 2)],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(PHOENIX),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            ME.activates(CHANDRA, 2),
            ME.targets_player(THEM),
            ME.has(Zone::Graveyard, CHANDRA, 1),
            stack(2),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(13),
        ]),
];

const BEACON_SCENARIOS: &[Scenario] = &[
    Scenario::new("Gatewatch Beacon moves a loyalty counter onto a planeswalker that enters")
        .interaction(&[JACE])
        .permanents(
            P0,
            &[Permanent::new(BEACON).counters(CounterKind::Loyalty, 3)],
        )
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .hand(P0, &[JACE])
        .actions(&[
            ME.casts(JACE),
            Resolve,
            Resolve,
            ME.yes(),
            ME.has_loyalty(JACE, 4),
            ME.has_loyalty(BEACON, 2),
        ]),
    Scenario::new("Gatewatch Beacon may keep its loyalty counter")
        .interaction(&[JACE])
        .permanents(
            P0,
            &[Permanent::new(BEACON).counters(CounterKind::Loyalty, 3)],
        )
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .hand(P0, &[JACE])
        .actions(&[
            ME.casts(JACE),
            Resolve,
            Resolve,
            ME.no(),
            ME.has_loyalty(JACE, 3),
            ME.has_loyalty(BEACON, 3),
        ]),
];

const TEFERI_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Teferi's emblem lets a loyalty ability be activated on an opponent's turn")
            .permanents(
                P0,
                &[Permanent::new(TEFERI).counters(CounterKind::Loyalty, 12)],
            )
            .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
            .library(vellum_scenario::P1, &[ISLAND, ISLAND, ISLAND])
            .actions(&[
                ME.activates(TEFERI, 2),
                Resolve,
                advance_to(2, TurnStep::Upkeep),
                THEM.passes(),
                ME.activates(TEFERI, 1),
                ME.answers(DecisionKind::TargetCount, Pick::Number { n: 0 }),
                ME.has_loyalty(TEFERI, 1),
            ]),
    ];

const ARCHAIC_SCENARIOS: &[Scenario] = &[
    Scenario::new("Abstruse Archaic copies an ability from a colorless source")
        .interaction(&[ROD])
        .battlefield(P0, &[ARCHAIC, ROD, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(ROD, 0),
            ME.targets_player(THEM),
            ME.activates(ARCHAIC, 0),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(18),
        ]),
    Scenario::new("Abstruse Archaic can't copy an ability from a blue source")
        .interaction(&[TIM, ROD])
        .battlefield(P0, &[ARCHAIC, TIM, ROD, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(TIM, 0),
            ME.targets_player(THEM),
            ME.can_activate(ARCHAIC, false),
        ]),
];

pub const BY_CARD: &[(&str, &[Scenario])] = &[
    (ARCHAIC, ARCHAIC_SCENARIOS),
    (BEACON, BEACON_SCENARIOS),
    (PHOENIX, PHOENIX_SCENARIOS),
    (LEORI, LEORI_SCENARIOS),
    (TEFERI, TEFERI_SCENARIOS),
];
