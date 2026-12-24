// Generated from the card store by `just card header`: notes go below the end marker.
//! Underworld Connections {1}{B}{B}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land has "{T}, Pay 1 life: Draw a card."
// End of the generated card header.
// Provisional (unread 8a50b0b33594, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnderworldConnections
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]))
            .effect(&draw(you(), 1)),
    ])
    .card();
