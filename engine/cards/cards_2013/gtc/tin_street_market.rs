// Generated from the card store by `just card header`: notes go below the end marker.
//! Tin Street Market {4}{R}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land has "{T}, Discard a card: Draw a card."
// End of the generated card header.
// Provisional (unread 4fee202e6b08, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TinStreetMarket
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::discard(Filter::Any),
    ]))
    .effect(&draw(you(), 1))])
    .card();
