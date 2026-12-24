//! Mana a player keeps as steps and phases end, and mana that pays only for some spells
//! ([CR 106.6]): "Some spells or abilities that produce mana restrict how that mana can be
//! spent".
//!
//! [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066

use vellum_card::CounterKind;
use vellum_engine::card::{Colors, ManaColor};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const COLLECTOR: &str = names::BRAZEN_COLLECTOR;
const HELGA: &str = names::HELGA_SKITTISH_SEER;
const KRAKILIN: &str = names::KRAKILIN;

/// "Until end of turn, you don't lose this mana as steps and phases end": the {R} is still
/// there after combat and in the end step, and gone in the next turn.
const KEPT_UNTIL_END_OF_TURN: &[Scenario] =
    &[
        Scenario::new("Brazen Collector's red mana lasts past combat until the turn ends")
            .battlefield(P0, &[COLLECTOR])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(COLLECTOR),
                advance_to(1, TurnStep::DeclareAttackers),
                Resolve,
                ME.mana(ManaColor::Red, 1),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
                ME.mana(ManaColor::Red, 1),
                advance_to(1, TurnStep::End),
                ME.mana(ManaColor::Red, 1),
                advance_to(2, TurnStep::Upkeep),
                ME.mana(ManaColor::Red, 0),
            ]),
    ];

/// Mana for creature spells with {X} in their mana costs pays any part of such a spell's cost,
/// whatever its mana value, and the draw trigger reads the chosen X ([CR 202.3e]).
///
/// [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
const BIG_OR_X_CREATURES: &[Scenario] = &[
    Scenario::new("Helga's mana pays a colored part of a small X creature spell")
        .interaction(&[KRAKILIN])
        .battlefield(P0, &[HELGA, names::FOREST, names::FOREST])
        .hand(P0, &[KRAKILIN])
        .actions(&[
            ME.activates(HELGA, 1),
            ME.chooses_color(Colors::GREEN),
            ME.casts(KRAKILIN),
            ME.x(1),
            Resolve,
            ME.counters(KRAKILIN, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("An X creature spell with mana value 4 makes Helga draw and grow")
        .interaction(&[KRAKILIN])
        .battlefield(
            P0,
            &[
                HELGA,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .hand(P0, &[KRAKILIN])
        .library(P0, &[names::ISLAND])
        .actions(&[
            ME.casts(KRAKILIN),
            ME.x(2),
            Resolve,
            ME.life(21),
            ME.has(Zone::Hand, names::ISLAND, 1),
            ME.counters(HELGA, CounterKind::PlusOne, 1),
            Resolve,
            ME.counters(KRAKILIN, CounterKind::PlusOne, 2),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (COLLECTOR, KEPT_UNTIL_END_OF_TURN),
    (HELGA, BIG_OR_X_CREATURES),
];
