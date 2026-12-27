// Generated from the card store by `just card header`: notes go below the end marker.
//! Paraselene {2}{W}
//! Sorcery
//!
//! Destroy all enchantments. You gain 1 life for each enchantment destroyed this way.
// End of the generated card header.
// Provisional (unread b808a3ea4e60, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Paraselene
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::Types(Types::ENCHANTMENT))),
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
        // A mutated enchantment creature is one enchantment made of two cards.
        Scenario::new("a destroyed mutated creature counts once")
            .interaction(&[Card::Gemrazer, Card::CourserOfKruphix])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::CourserOfKruphix,
                ],
            )
            .hand(P0, &[Card::Gemrazer, Card::Paraselene])
            .actions(&[
                MUTATE,
                Resolve,
                ME.no(),
                ME.casts(Card::Paraselene),
                Resolve,
                ME.has(Zone::Graveyard, Card::Gemrazer, 1),
                ME.has(Zone::Graveyard, Card::CourserOfKruphix, 1),
                ME.life(21),
            ]),
    ];
}
