//! Scenarios for an activated ability whose effect reads what its cost took
//! ([CR 608.2k](https://yawgatog.com/resources/magic-rules/#R6082k)): "If an ability's effect
//! refers to a specific untargeted object that has been previously referred to by that
//! ability's cost or trigger condition, it still affects that object even if the object has
//! changed characteristics." A sacrificed creature is read as it last existed on the
//! battlefield (CR 608.2h).
//!
//! Also a cost an effect offers as it resolves (CR 118.12): "[A player] may [do something].
//! If [that player] [does, doesn't, or can't], [effect]."

use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const MIREN: &str = names::MIREN_THE_MOANING_WELL;
const GROWTH: &str = names::GIANT_GROWTH;
const BEARS: &str = props::GREEN_CREATURE.card;
const POET: &str = names::ARROGANT_POET;

/// Miren's "You gain life equal to the sacrificed creature's toughness".
pub const SCENARIOS: &[Scenario] = &[
    // Giant Growth makes the 2/2 a 5/5 until end of turn. Sacrificed, it is a 2/2 card in the
    // graveyard, but the life gained is its toughness as it last existed: 5.
    Scenario::new("Miren gains the sacrificed creature's last known toughness")
        .interaction(&[GROWTH])
        .battlefield(
            P0,
            &[
                MIREN,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                BEARS,
            ],
        )
        .hand(P0, &[GROWTH])
        .actions(&[
            ME.casts(GROWTH),
            Resolve,
            ME.pt(BEARS, 5, 5),
            ME.activates(MIREN, 1),
            Resolve,
            ME.life(25),
        ]),
];

/// Arrogant Poet's "you may pay 2 life. If you do, it gains flying until end of turn":
/// paid, it flies, so the other player's 2/2 without flying or reach can't block it.
pub const ARROGANT_POET: &[Scenario] =
    &[
        Scenario::new("Arrogant Poet attacks, pays 2 life and gains flying")
            .battlefield(P0, &[POET])
            .battlefield(P1, &[BEARS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(POET),
                ME.yes(),
                ME.life(18),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(18),
                ME.controls(POET, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::MIREN_THE_MOANING_WELL, SCENARIOS),
    (names::ARROGANT_POET, ARROGANT_POET),
];
