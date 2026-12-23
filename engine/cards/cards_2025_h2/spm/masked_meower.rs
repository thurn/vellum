// Generated from the card store by `just card header`: notes go below the end marker.
//! Masked Meower {R}
//! Creature — Spider Cat Hero, 1/1
//!
//! Haste
//! Discard a card, Sacrifice this creature: Draw a card.
// End of the generated card header.
// Provisional (no-oracle, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaskedMeower
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::discard(Filter::Any),
        CostPart::SACRIFICE,
    ]))
    .effect(&draw(you(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MEOWER: &str = Card::MaskedMeower;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Masked Meower discards a card and sacrifices itself to draw a card")
                .battlefield(P0, &[MEOWER])
                .hand(P0, &[Card::Mountain])
                .library(P0, &[Card::Forest])
                .actions(&[
                    ME.activates(MEOWER, 0),
                    ME.has(Zone::Graveyard, Card::Mountain, 1),
                    ME.has(Zone::Graveyard, MEOWER, 1),
                    stack(1),
                    Resolve,
                    ME.has(Zone::Hand, Card::Forest, 1),
                ]),
        ];
}
