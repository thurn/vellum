// Generated from the card store by `just card header`: notes go below the end marker.
//! Fumigate {3}{W}{W}
//! Sorcery
//!
//! Destroy all creatures. You gain 1 life for each creature destroyed this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fumigate
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(creature())),
        Effect::GainLife {
            player: you(),
            amount: Amount::DestroyedThisWay,
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// The cast of Gemrazer for its mutate cost, its first option.
    const MUTATE: Action = Action::Cast {
        player: P0,
        card: Card::Gemrazer,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        // A mutated creature is one creature made of two cards.
        Scenario::new("a destroyed mutated creature counts once")
            .interaction(&[Card::Gemrazer])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::GrizzlyBears,
                ],
            )
            .hand(P0, &[Card::Gemrazer, Card::Fumigate])
            .actions(&[
                MUTATE,
                Resolve,
                ME.no(),
                ME.casts(Card::Fumigate),
                Resolve,
                ME.has(Zone::Graveyard, Card::Gemrazer, 1),
                ME.has(Zone::Graveyard, Card::GrizzlyBears, 1),
                ME.life(21),
            ]),
    ];
}
