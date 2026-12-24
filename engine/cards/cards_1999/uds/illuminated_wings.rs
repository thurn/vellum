// Generated from the card store by `just card header`: notes go below the end marker.
//! Illuminated Wings {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has flying.
//! {2}, Sacrifice this Aura: Draw a card.
// End of the generated card header.
// Provisional (unread 2aff7880e7dd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IlluminatedWings
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
