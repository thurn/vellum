// Generated from the card store by `just card header`: notes go below the end marker.
//! Rite of Ruin {5}{R}{R}
//! Sorcery
//!
//! Choose an order for artifacts, creatures, and lands. Each player sacrifices one permanent of
//! their choice of the first type, sacrifices two of their choice of the second type, then
//! sacrifices three of their choice of the third type.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiteOfRuin
    .abilities(&[Ability::spell().effect(&sacrifice_in_chosen_order(
        each_player(),
        &[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::LAND),
        ],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RITE: &str = Card::RiteOfRuin;

    pub const SCENARIOS: &[Scenario] = &[
        // Artifacts first: the artifact creature is gone before the creatures are chosen.
        Scenario::new("Rite of Ruin sacrifices each type before the next")
            .at(1, P0, TurnStep::PrecombatMain)
            .hand(P0, &[RITE])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(
                P1,
                &[
                    Card::Ornithopter,
                    Card::GrizzlyBears,
                    Prop::Vanilla,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .library(P0, &[Card::Plains])
            .library(P1, &[Card::Plains])
            .actions(&[
                ME.casts(RITE),
                Resolve,
                ME.chooses_named("Artifact"),
                ME.chooses_named("Creature"),
                ME.has(Zone::Graveyard, Card::Mountain, 3),
                THEM.has(Zone::Graveyard, Card::Ornithopter, 1),
                THEM.has(Zone::Graveyard, Card::GrizzlyBears, 1),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.has(Zone::Graveyard, Card::Forest, 2),
            ]),
    ];
}
