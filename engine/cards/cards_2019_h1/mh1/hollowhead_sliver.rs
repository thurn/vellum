// Generated from the card store by `just card header`: notes go below the end marker.
//! Hollowhead Sliver {2}{R}
//! Creature — Sliver, 2/2
//!
//! Sliver creatures you control have "{T}, Discard a card: Draw a card."
// End of the generated card header.
// Provisional (unread afe2078c4f5e, rulings, ui): `just set debt` says what is left to settle.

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
