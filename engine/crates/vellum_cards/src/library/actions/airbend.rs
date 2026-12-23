//! Airbend ([CR 701.65](https://yawgatog.com/resources/magic-rules/#R70165)).

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::names;

const LESSON: &str = names::AIRBENDING_LESSON;
const ANGEL: &str = names::SERRA_ANGEL;

/// The owner of an airbent card may cast it from exile
/// ([CR 701.65a](https://yawgatog.com/resources/magic-rules/#R70165a)): "for as long as it
/// remains exiled, its owner may cast it by paying {2} rather than paying its mana cost." The
/// opponent's two Islands couldn't pay Serra Angel's {3}{W}{W}.
pub const SCENARIOS: &[Scenario] = &[
    Scenario::new("The owner of an airbent creature casts it from exile for two mana")
        .battlefield(P0, &[names::PLAINS; 3])
        .hand(P0, &[LESSON])
        .library(P0, &[names::ISLAND; 2])
        .battlefield(P1, &[ANGEL, names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND; 2])
        .actions(&[
            ME.casts(LESSON),
            Resolve,
            THEM.has(Zone::Exile, ANGEL, 1),
            ME.has(Zone::Hand, names::ISLAND, 1),
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::PrecombatMain,
            },
            THEM.casts(ANGEL),
            THEM.tapped(names::ISLAND, 2),
            Resolve,
            THEM.controls(ANGEL, 1),
            THEM.has(Zone::Exile, ANGEL, 0),
        ]),
    Scenario::new("An airbent creature of your own waits in exile and is cast the same turn")
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                ANGEL,
            ],
        )
        .hand(P0, &[LESSON])
        .library(P0, &[names::ISLAND; 2])
        .library(P1, &[names::ISLAND; 2])
        .actions(&[
            ME.casts(LESSON),
            Resolve,
            ME.has(Zone::Exile, ANGEL, 1),
            ME.tapped(names::PLAINS, 3),
            ME.casts(ANGEL),
            ME.tapped(names::PLAINS, 5),
            Resolve,
            ME.controls(ANGEL, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(LESSON, SCENARIOS)];
