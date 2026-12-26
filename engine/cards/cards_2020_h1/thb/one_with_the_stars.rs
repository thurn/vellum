// Generated from the card store by `just card header`: notes go below the end marker.
//! One with the Stars {3}{U}
//! Enchantment — Aura
//!
//! Enchant creature or enchantment
//! Enchanted permanent is an enchantment and loses all other card types. (It still has its
//! abilities, but it's no longer a creature.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OneWithTheStars
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ENCHANTMENT),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::SetTypes(Types::ENCHANTMENT)],
        }),
    ])
    .card();
