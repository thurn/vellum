// Generated from the card store by `just card header`: notes go below the end marker.
//! Prophetic Ravings {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has haste and "{T}, Discard a card: Draw a card."
// End of the generated card header.
// Provisional (unread 010d3fbf8bec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PropheticRavings
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::HASTE),
                Modification::grant(0),
            ],
        }),
    ])
    .grants(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::discard(Filter::Any),
    ]))
    .effect(&draw(you(), 1))])
    .card();
