// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Begets Life {5}{B}{G}{U}
//! Sorcery
//!
//! Destroy all creatures and enchantments. Draw a card for each permanent destroyed this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathBegetsLife
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::Types(
            Types::CREATURE.union(Types::ENCHANTMENT),
        ))),
        Effect::Draw {
            player: Players::You,
            count: Amount::DestroyedThisWay,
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
        // A mutated creature is one permanent made of two cards, so it draws one card.
        Scenario::new("a destroyed mutated creature counts once")
            .interaction(&[Card::Gemrazer])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Swamp,
                    Card::Island,
                    Card::Plains,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::GrizzlyBears,
                ],
            )
            .hand(P0, &[Card::Gemrazer, Card::DeathBegetsLife])
            .actions(&[
                MUTATE,
                Resolve,
                ME.no(),
                ME.casts(Card::DeathBegetsLife),
                Resolve,
                ME.has(Zone::Graveyard, Card::Gemrazer, 1),
                ME.has(Zone::Graveyard, Card::GrizzlyBears, 1),
                ME.has_cards(Zone::Hand, 1),
            ]),
    ];
}
