// Generated from the card store by `just card header`: notes go below the end marker.
//! Hollowhead Sliver {2}{R}
//! Creature — Sliver, 2/2
//!
//! Sliver creatures you control have "{T}, Discard a card: Draw a card."
// End of the generated card header.
// Phase draft afe2078c4f5e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HollowheadSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::discard(Filter::Any),
    ]))
    .effect(&draw(you(), 1))])
    .card();
